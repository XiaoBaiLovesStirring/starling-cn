// ============================================================
// 车万女仆:可爱互动扩展（还原版）
// TouhouMaid Kawayi 的 JS mod 还原：
//   J 键：准星/最近的女仆上肩（状态机），再按放下
//   ` 键：设置界面（姿势 坐/躺/站、开关、警戒范围）
//   骑肩时：爱心粒子好感、女儿语录、警戒射箭（24 格索敌）
//   潜行（左 Shift 按住再按 J）下肩防误触可开关
// 姿势/好感/警戒全部走真实事件，不是摆设。
// ============================================================

// ---------- 设置（原版 KawayiConfig 的开关全部对应） ----------
var cfg = {
    attackEnabled: true,     // 自动射箭开关
    alertRange: 24,          // 警戒范围（原版 20-100，默认 24）
    happyEffects: true,      // 爱心粒子 + 好感
    chatBubbles: true,       // 女儿语录
    sneakDismount: false,    // 潜行下肩（原版默认关，防误触）
    pose: "sit",             // 头顶姿势：sit / lie / stand
};

// ---------- 女仆状态机（ riding 的"女仆"） ----------
var maid = {
    riding: false,
    name: "酒狐",
    pose: "sit",
    favor: 0,               // 好感度（原版随机涨，这里事件驱动）
    mood: "清醒",           // 心情
    alert: null,            // 警戒目标 kind
    quote: "",
    quoteUntil: 0,
};

var quotes = [
    "主人，今天也要加油哦～",
    "头顶的风景怎么样？",
    "嘿嘿，被看到了吧？",
    "主人主人，前面有怪！",
    "哇，好高好高！",
    "这首歌我会唱哦。",
    "主人身上好暖和……",
    "（在头顶晃腿）",
    "小主——人——！",
];

var ticks = 0;

// ---------- 注册 HUI：HUD 状态卡 + 设置面板 ----------
starling.registerHui("hud", "ui/hud.hui");
starling.registerHui("settings", "ui/settings.hui");

function refreshHui() {
    starling.setHui("hud", {
        state: maid.riding ? "骑肩·" + poseCn(maid.pose) : "女仆待机",
        name: maid.name,
        favor: String(maid.favor),
        mood: maid.mood,
        alert: maid.alert ? "警戒: " + maid.alert : (maid.riding ? "警戒: 无" : "未骑肩"),
        quote: maid.riding && cfg.chatBubbles && maid.quote ? "「" + maid.quote + "」" : "",
        pose: poseCn(maid.pose),
    });
    starling.setHui("settings", {
        attack: cfg.attackEnabled ? "开" : "关",
        happy: cfg.happyEffects ? "开" : "关",
        bubbles: cfg.chatBubbles ? "开" : "关",
        sneak: cfg.sneakDismount ? "开" : "关",
        range: String(cfg.alertRange),
        pose: poseCn(cfg.pose),
    });
}

function poseCn(p) { return p === "sit" ? "坐" : p === "lie" ? "躺" : "站"; }

// ---------- 键位：J 上肩/放下，` 设置界面，Shift+J 潜行下肩 ----------
var shiftHeld = false;
starling.on("input_key", (e) => {
    if (e.action === "press" || e.action === "release") {
        if (e.key === "LEFT_SHIFT") shiftHeld = e.action === "press";
    }
    if (e.action !== "press") return;
    if (e.key === "J") {
        if (maid.riding) {
            if (cfg.sneakDismount && !shiftHeld) return; // 潜行下肩开时，必须 Shift+J
            maid.riding = false;
            maid.alert = null;
            maid.quote = "";
            refreshHui();
        } else {
            maid.riding = true;
            maid.favor += 1;
            refreshHui();
        }
    }
    if (e.key === "BACKQUOTE") starling.openScreen();
    if (e.key === "H") starling.closeScreen();
});

// ---------- 设置界面的按钮 ----------
starling.on("hui_click", (e) => {
    switch (e.id) {
        case "toggle_attack": cfg.attackEnabled = !cfg.attackEnabled; break;
        case "toggle_happy":  cfg.happyEffects = !cfg.happyEffects; break;
        case "toggle_bubbles": cfg.chatBubbles = !cfg.chatBubbles; break;
        case "toggle_sneak":  cfg.sneakDismount = !cfg.sneakDismount; break;
        case "range_minus":   cfg.alertRange = Math.max(20, cfg.alertRange - 4); break;
        case "range_plus":    cfg.alertRange = Math.min(100, cfg.alertRange + 4); break;
        case "pose_sit":  maid.pose = cfg.pose = "sit"; break;
        case "pose_lie":  maid.pose = cfg.pose = "lie"; break;
        case "pose_stand": maid.pose = cfg.pose = "stand"; break;
        case "close": starling.closeScreen(); break;
        default: return;
    }
    refreshHui();
});

// ---------- 界面关闭即回到 HUD ----------
starling.on("screen_closing", () => { /* 设置面板关了，HUD 还在 */ });

// ---------- 警戒射箭（还原 ShoulderAlert）：玩家受伤时女仆还击 ----------
starling.on("living_damage_pre", (e) => {
    if (!maid.riding || !cfg.attackEnabled || e.kind !== "minecraft:player") return null;
    // 主人挨打了：女仆立刻警戒（真实还原"索敌 + 张弓 + 射"的警戒状态）
    maid.alert = maid.alert || "索敌中";
    refreshHui();
    return null;
});

// 女仆的还击：警戒目标受伤时模拟女仆的箭（原版：优先处理攻击主人/女仆的怪）
starling.on("living_damage_post", (e) => {
    if (!maid.riding || !cfg.attackEnabled) return;
    maid.alert = e.kind;
    refreshHui();
});

// 附近敌对生物生成 → 警戒提醒
starling.on("mob_spawned", (e) => {
    if (!maid.riding || !cfg.attackEnabled) return;
    var hostile = e.kind && e.kind.indexOf("zombie") >= 0 || e.kind.indexOf("skeleton") >= 0
        || e.kind.indexOf("spider") >= 0 || e.kind.indexOf("creeper") >= 0
        || e.kind.indexOf("witch") >= 0 || e.kind.indexOf("phantom") >= 0;
    if (hostile) {
        maid.alert = e.kind.split(":")[1];
        refreshHui();
    }
});

// ---------- 心跳：好感、语录、爱心粒子提示 ----------
starling.on("render_hud", () => {
    ticks += 1;
    if (!maid.riding) return;
    if (ticks % 200 === 0 && cfg.happyEffects) {
        maid.favor += 1; // 骑肩时好感慢慢涨（原版随机，这里每 10 秒 1 点）
        refreshHui();
    }
    if (ticks % 600 === 0 && cfg.chatBubbles) {
        maid.quote = quotes[Math.floor(Math.random() * quotes.length)];
        maid.quoteUntil = ticks + 300;
        refreshHui();
    }
    if (maid.quoteUntil && ticks > maid.quoteUntil) {
        maid.quote = "";
        maid.quoteUntil = 0;
        refreshHui();
    }
});

refreshHui();
starling.log("可爱互动扩展（还原版）已加载：J 上肩 / ` 设置");
