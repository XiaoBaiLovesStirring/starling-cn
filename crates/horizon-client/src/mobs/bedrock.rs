//! Bedrock geometry entity models (`render` on a content mod's living entity
//! type): a mod ships Blockbench box-UV geometry JSONs and textures under its
//! own `assets/`, the client bakes each one into a [`Part`] at load, and the
//! renderer draws a type's current one in place of its template's body.
//!
//! Bedrock's format carries the same data a vanilla `MeshDefinition` build
//! does: each bone is a named part whose `pivot` is the joint the part turns
//! about, exactly a vanilla part's pivot; its `cubes` are
//! [`CubeListBuilder::add_box_at`] boxes at absolute model coordinates with
//! the `[u, v]` corner of their faces on the texture (the vanilla builders'
//! `tex_offs`), and the geometry's `texturewidth`/`textureheight` size the
//! [`LayerDefinition`]. A bone's `rotation` is degrees, a part pose's
//! radians.

use super::{Mob, MobType, Part, Polygon};
use horizon_assets::resource_source::ResourceSource;
use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartId, PartPose};
use std::{borrow::Cow, collections::HashMap, sync::{Arc, RwLock}};

/// One model a type may draw: its baked bone tree, its texture's sprite name
/// in the packed atlas (`<mod>:<texture>`) and its display name.
struct BakedModel {
    id: String,
    name: Option<String>,
    part: Arc<Part>,
    texture: String,
}

/// The baked models of one type and which of them it draws.
struct KindModels {
    default: usize,
    current: Option<usize>,
    models: Vec<BakedModel>,
}

fn registry() -> &'static RwLock<HashMap<String, KindModels>> {
    static REGISTRY: std::sync::OnceLock<RwLock<HashMap<String, KindModels>>> =
        std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(HashMap::new()))
}

/// The model a type draws (`starling.setEntityModel`'s choice), the spec's
/// `default` entry until something switches.
/// Whether the type draws its body with a bedrock model (`render`), and
/// which model it currently shows: the vanilla rig's posing (the template
/// species' `anim`, which drives bones by name) must not touch the baked
/// skeleton.
pub(crate) fn selected(kind: &str) -> Option<usize> {
    let models = registry()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let models = models.get(kind)?;
    let at = models.current.unwrap_or(models.default);
    Some(at.min(models.models.len().saturating_sub(1)))
}

/// `starling.setEntityModel(kind, model)`: type `kind` draws the model `model`
/// (a `render` entry's id) from now on. False when either is unknown.
pub fn set_model(kind: &str, model: &str) -> bool {
    let mut models = registry()
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(models) = models.get_mut(kind) else {
        return false;
    };
    let Some(at) = models.models.iter().position(|m| m.id == model) else {
        return false;
    };
    models.current = Some(at);
    true
}

/// The body a bedrock-rendered type draws: its current baked layer's key and
/// the texture's sprite name. `render::body` asks this before the vanilla
/// species table; a type without a `render` spec (or one whose models never
/// baked) falls through unchanged.
pub fn body_override(m: &Mob) -> Option<(Cow<'static, str>, Cow<'_, str>)> {
    let at = selected(&m.kind.id)?;
    let models = registry()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let model = models.get(&m.kind.id)?.models.get(at)?;
    let key = format!("bedrock#{}", model.id);
    m.kind.layer(&key)?;
    Some((key.into(), Cow::Owned(model.texture.clone())))
}

/// The display names of a type's models, in spec order, the current one
/// marked (`▶`), for the model-selection UI's template values.
pub fn model_names(kind: &str) -> Vec<String> {
    let models = registry()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(models) = models.get(kind) else {
        return Vec::new();
    };
    let current = models.current.unwrap_or(models.default);
    models
        .models
        .iter()
        .enumerate()
        .map(|(at, model)| {
            let name = model.name.clone().unwrap_or_else(|| model.id.clone());
            if at == current {
                format!("▶ {name}")
            } else {
                name
            }
        })
        .collect()
}

/// Bakes every `render` model of the content types the load read, into their
/// types' `layers` (`bedrock#<model id>`), and fills the current-model
/// table. Reads the geometry JSONs through the resolved resource source, so
/// the mod's own `assets/` and a server pack's both work. A model that
/// doesn't parse is logged and left out; the type keeps its template's body.
pub fn load_models(root: &ResourceSource, types: &mut HashMap<String, MobType>) {
    let mut registry = registry()
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    registry.retain(|kind, _| types.contains_key(kind));
    for (id, kind) in types.iter_mut() {
        let Some(spec) = kind.render.as_ref() else {
            continue;
        };
        let Some(mod_id) = id.split_once(':').map(|(id, _)| id) else {
            continue;
        };
        let mut baked = Vec::new();
        for entry in &spec.models {
            let file = format!("assets/{mod_id}/{}", entry.model);
            let json = match root.read_to_string(&file) {
                Ok(json) => json,
                Err(error) => {
                    log::warn!("Horizon: {id}: bedrock model {file}: {error}");
                    continue;
                }
            };
            let layer = match parse_geometry(&json) {
                Ok(layer) => layer,
                Err(error) => {
                    log::warn!("Horizon: {id}: bedrock model {}: {error}", entry.id);
                    continue;
                }
            };
            let part = Arc::new(bake(&layer.bake_root()));
            kind.layers
                .insert(format!("bedrock#{}", entry.id), Arc::clone(&part));
            baked.push(BakedModel {
                id: entry.id.clone(),
                name: entry.name.clone(),
                part,
                texture: format!("{mod_id}:{}", entry.texture),
            });
        }
        if baked.is_empty() {
            continue;
        }
        let default = baked
            .iter()
            .position(|model| model.id == spec.default)
            .unwrap_or(0);
        registry.insert(
            id.clone(),
            KindModels {
                default,
                current: None,
                models: baked,
            },
        );
    }
}

/// One bone of a geometry, as the JSON gives it.
#[derive(serde::Deserialize)]
struct Bone {
    name: String,
    #[serde(default)]
    parent: Option<String>,
    #[serde(default)]
    pivot: Option<[f32; 3]>,
    #[serde(default)]
    rotation: Option<[f32; 3]>,
    #[serde(default)]
    cubes: Vec<Cube>,
}

/// One box of a bone: its UV is either the box-UV `[u, v]` corner, or the
/// per-face form (`"north": {"uv": [u, v], "uv_size": [w, h]}`, Blockbench's
/// per-face UV), where each face takes its own texture rect.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum CubeUv {
    Box([i32; 2]),
    Faces(std::collections::HashMap<String, FaceUv>),
}

/// One face's texture rect in the per-face UV form.
#[derive(serde::Deserialize)]
struct FaceUv {
    uv: [f32; 2],
    #[serde(default = "default_uv_size")]
    uv_size: [f32; 2],
}

fn default_uv_size() -> [f32; 2] {
    [1.0, 1.0]
}

/// One box of a bone.
#[derive(serde::Deserialize)]
struct Cube {
    origin: [f32; 3],
    /// Zero on an axis draws a flat sheet (the maid models' blink lids).
    size: [f32; 3],
    /// Box UV's `[u, v]` corner, or the per-face UV rects.
    uv: CubeUv,
    #[serde(default)]
    mirror: bool,
    /// Growth past the box, in texels, with the texture unchanged.
    #[serde(default)]
    inflate: Option<f32>,
}

/// The `description` fields the build reads (`texturewidth`,
/// `textureheight`); the format's other description fields are ignored.
#[derive(serde::Deserialize, Default)]
struct Description {
    #[serde(default)]
    texturewidth: Option<u32>,
    #[serde(default)]
    textureheight: Option<u32>,
    /// Blockbench's underscored spellings (`texture_width`); either form wins.
    #[serde(default)]
    texture_width: Option<u32>,
    #[serde(default)]
    texture_height: Option<u32>,
}

impl Description {
    fn width(&self) -> Option<u32> {
        self.texturewidth.or(self.texture_width)
    }
    fn height(&self) -> Option<u32> {
        self.textureheight.or(self.texture_height)
    }
}

/// Parses one geometry's JSON — the `geometry.<name>` object form, or the
/// `minecraft:geometry` array form — into a [`LayerDefinition`].
pub fn parse_geometry(json: &str) -> Result<LayerDefinition, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("invalid JSON: {e}"))?;
    let (description, bones) = geometry_of(&value)?;
    let texture_width = description.width().unwrap_or(64).clamp(1, 16384);
    let texture_height = description.height().unwrap_or(64).clamp(1, 16384);
    let mut mesh = MeshDefinition::new();
    // Bones may list a child before its parent: add the ones whose parent is
    // placed until the rest stop moving. A bone that never places has a
    // parent that doesn't exist, or rides a cycle with its neighbours.
        let mut placed: HashMap<String, PartId> = HashMap::new();
        let mut pivots: HashMap<String, [f32; 3]> = HashMap::new();
        let mut remaining: Vec<Bone> = bones;
        while !remaining.is_empty() {
            let mut next = Vec::new();
            let placed_before = placed.len();
            for bone in remaining {
                let parent = match bone.parent.as_deref() {
                    None => mesh.root(),
                    Some(parent) => match placed.get(parent) {
                        Some(&at) => at,
                        None => {
                            next.push(bone);
                            continue;
                        }
                    },
                };
                if placed.contains_key(&bone.name) {
                    return Err(format!("bone {} is named twice", bone.name));
                }
                let pivot = bone.pivot.unwrap_or([0.0, 0.0, 0.0]);
                // A root's parent is the engine frame's own origin, so its
                // offset is the pivot placed outright; a child's is its
                // pivot placed minus its parent's pivot placed.
                let offset = match bone.parent.as_deref() {
                    None => frame(pivot),
                    Some(parent) => {
                        offset_from(pivot, pivots.get(parent).copied().unwrap_or([0.0; 3]))
                    }
                };
                let at = mesh.add_or_replace_child(
                    parent,
                    &bone.name,
                    bone_cubes(&bone, pivot),
                    pose(&bone, offset),
                );
                placed.insert(bone.name.clone(), at);
                pivots.insert(bone.name, pivot);
            }
        // The rest never placed: a missing parent, or a cycle.
        if placed.len() == placed_before {
            let names: Vec<String> = next.iter().map(|bone| bone.name.clone()).collect();
            return Err(format!("bones {names:?} never place under a parent"));
        }
        remaining = next;
    }
    Ok(LayerDefinition::create(mesh, texture_width, texture_height))
}

/// An absolute bedrock point in the engine's model frame: the engine's
/// model space is vanilla Java's (y down, the ground at 24), a bedrock
/// geometry's is y up with the ground at 0 — so y flips about the ground
/// line. x and z carry over: bedrock entities face -z and keep their left
/// bones at +x, exactly the java models' conventions (villager nose at
/// -z, leftArm at +5).
fn frame(p: [f32; 3]) -> [f32; 3] {
    [p[0], 24.0 - p[1], p[2]]
}

/// A part's offset from its parent's origin: the pivots' placed points
/// differ (bedrock pivots are absolute in model space; the engine's parts
/// pose relative to their parent, so a child's pivot must be relative).
/// Roots take `frame(pivot)` outright (their parent is the frame origin).
fn offset_from(pivot: [f32; 3], parent_pivot: [f32; 3]) -> [f32; 3] {
    let a = frame(pivot);
    let b = frame(parent_pivot);
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A cube's corner in its bone's local space: the bone's pivot is the local
/// origin, so the placed point of the cube minus the placed point of the
/// pivot — only y's sign flips (`placed`'s ground-line offset cancels).
/// A bedrock box's origin is its bottom corner (it grows up), the engine's
/// its top corner (it grows down): the y origin takes the box's top.
fn cube_local(pivot: [f32; 3], origin: [f32; 3], size: [f32; 3]) -> [f32; 3] {
    [
        origin[0] - pivot[0],
        pivot[1] - origin[1] - size[1],
        origin[2] - pivot[2],
    ]
}

/// A bone's pose: its pivot (the joint its cubes and children turn about)
/// already placed and made relative to its parent, and its rotation in
/// radians. The angle signs: the y flip makes the frame left-handed
/// (x, z carried over), so a bedrock rotation about x or z negates, and
/// one about y (whose axis the flip moves) keeps its sign.
fn pose(bone: &Bone, offset: [f32; 3]) -> PartPose {
    let rotation = bone.rotation.unwrap_or([0.0, 0.0, 0.0]);
    PartPose::offset_and_rotation(
        offset[0],
        offset[1],
        offset[2],
        -rotation[0].to_radians(),
        rotation[1].to_radians(),
        -rotation[2].to_radians(),
    )
}

/// A bone's boxes, each at its own place on the texture (box UV or per-face).
fn bone_cubes(bone: &Bone, pivot: [f32; 3]) -> CubeListBuilder {
    let mut cubes = CubeListBuilder::create();
    for cube in &bone.cubes {
        let grow = cube
            .inflate
            .map(CubeDeformation::new)
            .unwrap_or(CubeDeformation::NONE);
        let origin = cube_local(pivot, cube.origin, cube.size);
        cubes = cubes.set_mirror(cube.mirror);
        cubes = match &cube.uv {
            CubeUv::Box(uv) => cubes.add_box_at(origin, cube.size, grow, *uv),
            CubeUv::Faces(faces) => {
                // Direction::ALL's order: down, up, north, south, west, east.
                // A face the JSON omits gets the all-zero rect, which hides it.
                let mut rects = [[0.0f32; 4]; 6];
                for (name, face) in faces {
                    let at = match name.as_str() {
                        "down" => 0,
                        "up" => 1,
                        "north" => 2,
                        "south" => 3,
                        "west" => 4,
                        "east" => 5,
                        _ => continue,
                    };
                    rects[at] = [
                        face.uv[0],
                        face.uv[1],
                        face.uv[0] + face.uv_size[0],
                        face.uv[1] + face.uv_size[1],
                    ];
                }
                cubes.add_box_face_uv(origin, cube.size, grow, rects)
            }
        };
    }
    cubes
}

/// The geometry description and its bones, whichever form the format gives.
fn geometry_of(value: &serde_json::Value) -> Result<(Description, Vec<Bone>), String> {
    let fail = || "no geometry description".to_owned();
    if let Some(array) = value["minecraft:geometry"].as_array() {
        let at = array
            .iter()
            .find(|g| g["description"].is_object())
            .ok_or_else(fail)?;
        let description: Description =
            serde_json::from_value(at["description"].clone()).map_err(|e| e.to_string())?;
        let bones: Vec<Bone> =
            serde_json::from_value(at["bones"].clone()).map_err(|e| e.to_string())?;
        return Ok((description, bones));
    }
    let object = value.as_object().ok_or_else(fail)?;
    let at = object
        .iter()
        .find(|(key, value)| key.starts_with("geometry.") && value.is_object())
        .map(|(_, value)| value)
        .ok_or_else(fail)?;
    // The object form's fields sit on the geometry object itself.
    let description: Description = serde_json::from_value(at.clone()).map_err(|e| e.to_string())?;
    let bones: Vec<Bone> = serde_json::from_value(at["bones"].clone()).map_err(|e| e.to_string())?;
    Ok((description, bones))
}

/// A baked [`ModelPart`] as a render [`Part`] (`mobs::model_layers::from_part`
/// the other way round): the polygons' corners and texture coordinates
/// carried over as they are, children in drawing order.
fn bake(model: &ModelPart) -> Part {
    let pose = model.store_pose();
    let polygons = model
        .polygons
        .iter()
        .map(|poly| Polygon {
            normal: poly.normal,
            vertices: poly
                .vertices
                .map(|v| [v.pos[0], v.pos[1], v.pos[2], v.u, v.v]),
            cull_back: false,
        })
        .collect();
    Part {
        name: String::new(),
        pose: [
            pose.x,
            pose.y,
            pose.z,
            pose.x_rot,
            pose.y_rot,
            pose.z_rot,
            pose.x_scale,
            pose.y_scale,
            pose.z_scale,
        ],
        polygons,
        children: model
            .children()
            .map(|(name, child)| {
                let mut part = bake(child);
                part.name = name.to_owned();
                part
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A geometry in the object form: bones out of parent order, degrees of
    /// rotation, a mirrored cube and a flat sheet.
    const GEOMETRY: &str = r#"{"format_version":"1.12.0","geometry.maid":{
        "texturewidth":128,"textureheight":128,
        "bones":[
            {"name":"blink","parent":"head","pivot":[0,0,0],"cubes":[{"origin":[-4,18,-4.001],"size":[8,8,0],"uv":[45,10]}]},
            {"name":"head","pivot":[0,18,0],"rotation":[30,10,10],
             "cubes":[{"origin":[-4,18,-4],"size":[8,8,8],"uv":[40,0],"mirror":true},{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0],"inflate":0.5}]}
        ]}}"#;

    #[test]
    fn a_geometry_builds_a_layer_of_its_bones_and_cubes() {
        let layer = parse_geometry(GEOMETRY).unwrap();
        assert_eq!((layer.texture_width, layer.texture_height), (128, 128));
        let part = layer.bake_root();
        let head = part.get_child("head").unwrap();
        // The pivot placed in the engine frame: bedrock y 18 (up from the
        // ground) is engine y 6 (down from the frame's top).
        assert_eq!([head.x, head.y, head.z], [0.0, 6.0, 0.0]);
        // Degrees to radians, x and z negated by the y flip (y keeps).
        assert!((head.x_rot + 30f32.to_radians()).abs() < 1e-6);
        assert!((head.y_rot - 10f32.to_radians()).abs() < 1e-6);
        assert!((head.z_rot + 10f32.to_radians()).abs() < 1e-6);
        // The head box in the bone's local space: a java-style cube over
        // the pivot (-4, -8, -4), spanning y -8..0 (engine abs -2..6).
        let min_y = head
            .polygons
            .iter()
            .flat_map(|p| p.vertices.iter())
            .map(|v| v.pos[1])
            .fold(f32::MAX, f32::min);
        assert!((min_y + 8.0).abs() < 1e-5);
        // Two cubes, the flat sheet first (bone order), the mirrored one's
        // faces carry the mirror's winding (its vertices reversed in bake).
        assert_eq!(head.polygons.len(), 6 + 6);
        // The child before its parent placed after it: a root bone's
        // child, its offset relative to the head's pivot.
        let blink = head.get_child("blink").unwrap();
        assert_eq!([blink.x, blink.y, blink.z], [0.0, 18.0, 0.0]);
    }

    #[test]
    fn a_bone_cycle_and_a_missing_parent_are_refused() {
        let cycle = r#"{"format_version":"1.12.0","geometry.m":{"bones":[
            {"name":"a","parent":"b"},{"name":"b","parent":"a"}]}}"#;
        assert!(parse_geometry(cycle).is_err());
        let orphan = r#"{"format_version":"1.12.0","geometry.m":{"bones":[
            {"name":"a","parent":"nope"}]}}"#;
        assert!(parse_geometry(orphan).is_err());
    }

    #[test]
    fn the_array_form_parses_its_description() {
        let json = r#"{"format_version":"1.12.0","minecraft:geometry":[
            {"description":{"texturewidth":64,"textureheight":32},
             "bones":[{"name":"body","cubes":[{"origin":[0,0,0],"size":[4,4,4],"uv":[0,0]}]}]}]}"#;
        let layer = parse_geometry(json).unwrap();
        assert_eq!((layer.texture_width, layer.texture_height), (64, 32));
        assert!(layer.bake_root().get_child("body").is_some());
    }

    /// A per-face-UV cube (Blockbench's `"north": {"uv": …, "uv_size": …}`),
    /// with the underscored `texture_width` description, in the new format.
    const PER_FACE: &str = r#"{"format_version":"1.12.0","minecraft:geometry":[
        {"description":{"texture_width":128,"texture_height":128},
         "bones":[{"name":"ear","cubes":[
            {"origin":[0,0,0],"size":[2,4,1],
             "uv":{"north":{"uv":[46,72],"uv_size":[2,4]},
                   "south":{"uv":[50,72],"uv_size":[2,4]},
                   "up":{"uv":[46,70],"uv_size":[2,1]}}}]}]}]}"#;

    #[test]
    fn a_per_face_uv_cube_takes_its_own_rects_and_hides_the_rest() {
        let layer = parse_geometry(PER_FACE).unwrap();
        assert_eq!((layer.texture_width, layer.texture_height), (128, 128));
        let ear = layer.bake_root().get_child("ear").unwrap();
        // North, south and up only; the other three faces are hidden.
        assert_eq!(ear.polygons.len(), 3);
        let north = &ear.polygons[1]; // bake 的面序: down, up, west, north, east, south
        // North's rect is (46, 72)–(48, 76) of a 128×128 texture.
        assert!((north.vertices[0].u * 128.0 - 48.0).abs() < 1e-4);
        assert!((north.vertices[0].v * 128.0 - 72.0).abs() < 1e-4);
        assert!((north.vertices[2].u * 128.0 - 46.0).abs() < 1e-4);
        assert!((north.vertices[2].v * 128.0 - 76.0).abs() < 1e-4);
    }

#[test]
fn real_maid_models_sit_in_the_vanilla_frame() {
    for f in ["wine_fox_taisho.json", "wine_fox_maid.json"] {
        let layer = parse_geometry(&include_str!(f).unwrap()).unwrap();
        let part = layer.bake_root();
        // Every vertex in world-ish terms: walk the tree, accumulate offsets.
        fn bounds(p: &ModelPart, off: [f32; 3]) -> (f32, f32) {
            let o = [off[0] + p.x, off[1] + p.y, off[2] + p.z];
            let mut lo = f32::MAX; let mut hi = f32::MIN;
            for poly in &p.polygons { for v in &poly.vertices {
                let y = o[1] + v.pos[1];
                lo = lo.min(y); hi = hi.max(y);
            }}
            for (_, c) in p.children() { let (a, b) = bounds(c, o); lo = lo.min(a); hi = hi.max(b); }
            (lo, hi)
        }
        let (lo, hi) = bounds(&part, [0.0; 3]);
        println!("{} ground={:.1} top={:.1}", name, lo, hi);
        // The feet's vertices sit on the ground line (24); the rest of the
        // body stands above it (smaller engine y), the fox tails' tips
        // highest. (Rotations ignored: bounds are rough.)
        assert!((hi - 24.0).abs() < 0.5, "feet on the ground line");
        assert!(lo > -60.0 && lo < 0.0, "body above the ground line");
    }
}
}
