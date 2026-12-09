// ============================================================
// 车万女仆:行为扩展（还原版）
// 依赖：内容包 touhou_little_maid 提供实体 touhou_little_maid:maid
//   （模板 minecraft:wolf —— 右键用骨头驯服 = 收养，跟随主人、
//    坐下/起立、语音包 ambient/hurt/death 由内容包播放）
// 本 mod 提供行为层：
//   · 收养反馈：驯服女仆时播语音、涨好感、出语录
//   · 喂食好感：手持食物/骨头右键女仆 → 好感 +
//   · 警戒系统：女仆或主人被打 → 警戒状态 + 警戒语音
//   · 女仆语录：收养后随机聊天气泡（HUI）
//   · 状态卡：HUI 显示 好感/收养数/警戒/语录/操作提示
//   · K 键：与最近女仆互动（摸头：好感 +2 + 爱心语音）
// ============================================================

var MAID_KIND = "touhou_little_maid:maid";

// ---------- 女仆名册（驯服即入册，事件驱动持久内存） ----------
var roster = {};            // entity id -> { name, favor, tamedBy, mood }
var tamedCount = 0;
var favor = 0;              // 主人总好感
var alert = "";             // 警戒文本
var alertUntil = 0;
var quote = "";
var quoteUntil = 0;
var maidState = "等待女仆";
var hint = "骨头右键收养 · K 摸头";
var petCooldown = 0;        // 摸头冷却（tick）
var ambientTick = 0;        // 心跳节流

var names = ["酒狐", "小铃", "妖梦", "魔理沙", "灵梦", "芙兰", "咲夜", "美铃"];

var quotesHappy = [
    "主人，今天也要加油哦～",
    "任务完成！表扬我吧！",
    "嘿嘿，被夸奖了吧？",
    "要喝茶还是点心？",
    "女仆的义务，就是让主人开心！",
    "庭院扫干净啦～",
    "这首歌，我会唱哦。",
];
var quotesIdle = [
    "主人在忙什么呢……",
    "好无聊，陪我玩嘛。",
    "我的围裙好看吗？",
    "时计塔的钟又响了。",
    "红茶要第二泡才香。",
];
var quotesAlert = [
    "主人小心！有敌人在附近！",
    "竟敢对主人出手……！",
    "我要保护主人！",
];
var quotesHurt = [
    "好痛……主人救我！",
    "可恶，居然偷袭！",
    "呜……还可以撑住。",
];

function pick(arr) {
    return arr[Math.floor(Math.random() * arr.length)];
}

function maidName(id) {
    var r = roster[id];
    return r ? r.name : "女仆";
}

function addFavor(id, n) {
    var r = roster[id];
    if (!r) return;
    r.favor += n;
    favor += n;
    if (r.favor >= 100) { r.mood = "亲密"; }
    else if (r.favor >= 40) { r.mood = "开心"; }
    else if (r.favor >= 10) { r.mood = "熟悉"; }
    else { r.mood = "陌生"; }
}

function say(text, ticks) {
    quote = text;
    quoteUntil = tick + (ticks || 100);
}

function setAlert(text) {
    alert = text;
    alertUntil = tick + 140;
}

var tick = 0;

// ---------- 收养：驯服成功（AnimalTameEvent） ----------
starling.on("animal_tame", function (e) {
    if (e.kind !== MAID_KIND) return;
    var id = String(e.entity);
    if (!roster[id]) {
        roster[id] = {
            name: names[tamedCount % names.length],
            favor: 10,
            mood: "熟悉",
        };
        tamedCount += 1;
        favor += 10;
    }
    maidState = "已收养 ×" + tamedCount;
    hint = "K 摸头 · 手持食物右键喂食";
    say("从今天起，我就是主人的女仆" + roster[id].name + "了！", 140);
});

// ---------- 喂食 / 摸头入口：手持物品右键女仆 ----------
starling.on("item_interact_mob", function (e) {
    if (e.kind !== MAID_KIND) return;
    var id = String(e.entity);
    var isMaid = roster[id] !== undefined;
    if (!isMaid) {
        // 未收养：提示驯服
        if (e.item === "minecraft:bone") {
            hint = "继续用骨头，驯服后就跟你走了！";
        }
        return;
    }
    if (e.item === "minecraft:bone") {
        addFavor(id, 3);
        say(pick(quotesHappy), 120);
    } else if (e.item === "minecraft:sweet_berries" || e.item === "minecraft:cookie"
        || e.item === "minecraft:cake" || e.item === "minecraft:pumpkin_pie") {
        addFavor(id, 5);
        say("哇，是主人亲手给的点心！", 120);
    } else if (e.item === "minecraft:gunpowder" || e.item === "minecraft:spider_eye") {
        addFavor(id, -2);
        say("呜……这个不能吃啦！", 100);
    }
});

// ---------- 警戒：女仆被打 ----------
starling.on("living_damage_pre", function (e) {
    var id = String(e.entity || "");
    if (e.kind !== MAID_KIND || !roster[id]) return;
    addFavor(id, -1);
    setAlert("警戒！女仆被攻击了（伤害 " + (e.new_damage || "?") + "）");
    say(pick(quotesHurt), 120);
});

// ---------- 女仆阵亡 ----------
starling.on("living_death", function (e) {
    if (e.kind !== MAID_KIND) return;
    var id = String(e.entity || "");
    if (roster[id]) {
        say("呜……" + roster[id].name + "倒下了……（好感清零）", 200);
        favor -= roster[id].favor;
        delete roster[id];
        tamedCount = Math.max(0, tamedCount - 1);
        maidState = tamedCount > 0 ? "已收养 ×" + tamedCount : "等待女仆";
    }
});

// ---------- K 键：摸头最近的女仆（状态卡操作） ----------
starling.on("input_key", function (e) {
    if (e.key !== "K" || e.action !== "press") return;
    if (tick < petCooldown) { hint = "摸得太快了，让女仆缓一缓……"; return; }
    petCooldown = tick + 30;
    // 最近女仆 = 名册里最新收养的那只（无实体距离 API，用名册末位）
    var last = null;
    for (var id in roster) last = id;
    if (!last) { hint = "还没有女仆：用骨头右键女仆收养"; return; }
    addFavor(last, 2);
    say(pick(quotesHappy), 100);
    hint = "摸头成功：好感 +2";
});

// ---------- 心跳：女仆日常（每秒节流） ----------
starling.on("client_tick_post", function () {
    tick += 1;
    if (tick % 20 !== 0) return;
    // 语录过期
    if (quote && tick > quoteUntil) quote = "";
    if (alert && tick > alertUntil) alert = "";
    ambientTick += 1;
    var hasMaid = false;
    for (var _ in roster) { hasMaid = true; break; }
    if (hasMaid) {
        maidState = "跟随中 ×" + tamedCount;
        // 每 25 秒左右一句闲聊
        if (ambientTick % 25 === 0 && Math.random() < 0.6) {
            say(favor >= 40 ? pick(quotesHappy) : pick(quotesIdle), 160);
        }
    } else {
        maidState = "等待女仆";
        hint = "骨头右键收养 · /summon touhou_little_maid:maid 召唤";
    }
    // 状态卡每秒刷新
    var r = null;
    for (var k in roster) r = roster[k];
    starling.setHui("maid_hud", {
        maid_state: maidState,
        favor: String(favor) + (r ? "（" + r.mood + "）" : ""),
        tamed: String(tamedCount),
        alert: alert || "平安无事",
        quote: quote || "",
        hint: hint,
    });
});

starling.registerHui("maid_hud", "ui/hud.hui");
starling.setHui("maid_hud", {
    maid_state: "等待女仆",
    favor: "0",
    tamed: "0",
    alert: "平安无事",
    quote: "",
    hint: "骨头右键收养 · /summon touhou_little_maid:maid 召唤",
});

// ============================================================
// 模型切换（B 键：模型选择界面）
// 内容包 maid.json 的 render 字段列出全部女仆模型，
// 引擎按 assets/touhou_little_maid/ 下的 bedrock 几何 JSON
// 与贴图烘焙；starling.setEntityModel(kind, model) 局内切换。
// ============================================================
var MODELS = [
    "hakurei_reimu", "kirisame_marisa", "alice_margatroid", "izayoi_sakuya",
    "hong_meiling", "patchouli_knowledge", "remilia_scarlet",
    "flandre_scarlet", "cirno", "chen",
];
var MODEL_KIND = MAID_KIND;

function modelLabel(id) {
    var map = {
        hakurei_reimu: "博丽灵梦", kirisame_marisa: "雾雨魔理沙",
        alice_margatroid: "爱丽丝", izayoi_sakuya: "十六夜咲夜",
        hong_meiling: "红美铃", patchouli_knowledge: "帕秋莉",
        remilia_scarlet: "蕾米莉亚", flandre_scarlet: "芙兰朵露",
        cirno: "琪露诺", chen: "橙",
    };
    return map[id] || id;
}

// 生成 models.hui 的模板值：每行一个按钮标签，标记当前模型 ▶
var currentModel = "hakurei_reimu";
function refreshModelsHui() {
    var data = {};
    for (var i = 0; i < MODELS.length; i++) {
        data["m" + i] = (MODELS[i] === currentModel ? "▶ " : "") + modelLabel(MODELS[i]);
    }
    starling.setHui("models", data);
}

starling.registerHui("models", "ui/models.hui");
refreshModelsHui();

starling.on("input_key", function (e) {
    if (e.key === "B" && e.action === "press") {
        refreshModelsHui();
        starling.openScreen();
    }
});

starling.on("hui_click", function (e) {
    if (e.hui !== "models") return;
    if (e.id === "close") { starling.closeScreen(); return; }
    if (e.id.indexOf("model_") !== 0) return;
    var id = e.id.slice(6);
    if (MODELS.indexOf(id) < 0) return;
    starling.setEntityModel(MODEL_KIND, id);
    currentModel = id;
    refreshModelsHui();
});
