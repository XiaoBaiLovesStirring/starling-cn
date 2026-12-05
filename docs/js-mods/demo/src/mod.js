// 演示 mod：HUI 界面、武器伤害上限、物品与生物事件。
// 事件清单见 crates/horizon-client/src/game/native_hooks/js_mods.rs 的注释。

// 注册 HUI 文档（JSON），按 H 键打开 JS mods 的界面画它。
starling.registerHui("main", "ui/main.hui");
starling.setHui("main", { title: "演示 mod" });

// 键位监听：按下 H 打开界面，J 关闭。
starling.on("input_key", (e) => {
    if (e.action !== "press") return;
    if (e.key === "H") starling.openScreen();
    if (e.key === "J") starling.closeScreen();
});

// 界面按钮点击。
starling.on("hui_click", (e) => {
    starling.log("点击了 " + e.id);
    if (e.id === "close") starling.closeScreen();
});

// 武器伤害上限：单次伤害超过 10 的压到 10。
starling.on("living_damage_pre", (e) => {
    if (e.new_damage > 10) return { new_damage: 10 };
    return null;
});

// 武器攻击与横扫：听，也可以取消。
starling.on("item_attack", (e) => starling.log("攻击 " + e.kind + "，武器 " + e.item));
starling.on("sweep_attack", (e) => {
    // 想禁横扫就返回 { sweeping: false }
    return null;
});

// 物品：耐久损耗、丢弃、拾取、合成、右键。
starling.on("damage_item", (e) => starling.log(e.item + " 掉了 " + e.amount + " 点耐久"));
starling.on("item_toss", (e) => null);            // 返回 { cancel: true } 丢不出去
starling.on("item_picked_up", (e) => null);       // 返回 { pickup: "deny" } 拾不起来
starling.on("item_crafted", (e) => starling.log("合成了 " + e.recipe + " x" + e.count));
starling.on("right_click_item", (e) => null);     // 返回 { cancel: true } 跳过使用

// 生物：生成、受伤、驯服、消失。
starling.on("mob_spawned", (e) => starling.log(e.kind + " 生成于 " + e.dimension));
starling.on("animal_tame", (e) => null);          // 返回 { cancel: true } 驯不服
starling.on("mob_despawn", (e) => null);          // 返回 { despawn: "deny" } 不消失

// 天气与聊天。
starling.on("weather_change", (e) => null);       // 返回 { cancel: true } 不变天
starling.on("client_chat", (e) => null);          // 返回 { message: "…" } 改写消息

// 界面每帧：改动态文字。
starling.on("screen_render", () => null);
