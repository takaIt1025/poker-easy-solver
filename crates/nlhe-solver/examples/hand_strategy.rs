//! コンボ別戦略の詳細表示 example。
//!
//! 現在の収束結果では「全コンボ平均」しか見えていない。
//! このサンプルは特定のハンド (コンボ) がどのアクションを何 % で選んでいるかを
//! 個別に表示し、GTO ソルバーとの比較や戦略解釈を可能にする。
//!
//! ゲーム設定は srp_flop.rs / convergence.rs と共通:
//! - ボード: Td 9d 6h
//! - OOP (BB): QQ-22, AQs-A2s, KTs-K9s, QTs-Q9s, JTs, T9s, 98s, 87s, 76s, 65s, AQo-ATo, KQo-KJo
//! - IP (BTN): AA-TT, AKs-ATs, KQs-KJs, QJs, JTs, T9s, 98s, 87s, AKo-AJo, KQo
//! - starting_pot=10, effective_stack=95, raise_cap=1
//! - 2000 反復
//!
//! 使い方:
//! ```
//! cargo run --example hand_strategy -p nlhe-solver --release
//! ```

use eval::{Card, Range};
use eval::range::combo_index;
use game_nlhe::{Action, BetSize, GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;

/// アクション名を短い文字列に変換。
fn action_name(a: &Action) -> String {
    match a {
        Action::Check => "Check".to_string(),
        Action::Fold  => "Fold".to_string(),
        Action::Call  => "Call".to_string(),
        Action::Bet(s) => format!("Bet{:.0}", s.fraction() * 100.0),
        Action::Raise => "Raise".to_string(),
        Action::AllIn => "AllIn".to_string(),
    }
}

/// アクション名を固定幅にパディングして返す (テーブル表示用)。
fn action_col(a: &Action) -> String {
    match a {
        Action::Check  => "Check ".to_string(),
        Action::Fold   => "Fold  ".to_string(),
        Action::Call   => "Call  ".to_string(),
        Action::Bet(s) => format!("Bet{:.0}  ", s.fraction() * 100.0),
        Action::Raise  => "Raise ".to_string(),
        Action::AllIn  => "AllIn ".to_string(),
    }
}

/// 特定コンボ (c1, c2) の戦略を表示する。
/// - ノード key に対応する node が存在しない場合は "(ノードなし)" を表示。
/// - コンボがアクティブでない (ブロッカー等でレンジ外) 場合は "(range外)" を表示。
fn print_combo_strategy(
    label: &str,
    c1_str: &str,
    c2_str: &str,
    actions: &[Action],
    trainer: &NLHERangeCFRTrainer,
    history: &[Action],
    is_oop: bool,
    board: &[Card],
) {
    let c1 = match Card::parse(c1_str) {
        Some(c) => c,
        None => { println!("  {:<22} ✗ カードパースエラー: {}", label, c1_str); return; }
    };
    let c2 = match Card::parse(c2_str) {
        Some(c) => c,
        None => { println!("  {:<22} ✗ カードパースエラー: {}", label, c2_str); return; }
    };

    // ボードとのブロッカーチェック
    if board.contains(&c1) || board.contains(&c2) {
        println!("  {:<22} (board blockerにより除外)", label);
        return;
    }

    let idx = combo_index(c1, c2);

    // アクティブかどうか確認
    let range = if is_oop { &trainer.range_oop } else { &trainer.range_ip };
    if !range.combos[idx] {
        println!("  {:<22} (range外)", label);
        return;
    }

    // ノードキー (range_cfr.rs と同じ形式)
    let key = format!("{:?}", history);

    let node_map = if is_oop { &trainer.nodes_oop } else { &trainer.nodes_ip };
    let strat = match node_map.get(&key) {
        Some(node) => node.avg_strategy(idx),
        None => { println!("  {:<22} (ノードなし)", label); return; }
    };

    // 表示
    let strategy_str: String = actions.iter().zip(strat.iter())
        .map(|(a, &f)| format!("{} {:5.1}%", action_col(a), f * 100.0))
        .collect::<Vec<_>>()
        .join("  |  ");
    println!("  {:<22} {}", label, strategy_str);
}

/// テーブルヘッダーを出力する。
fn print_table_header(actions: &[Action]) {
    let header: String = actions.iter()
        .map(|a| format!("{} {:>5}", action_col(a), ""))
        .collect::<Vec<_>>()
        .join("  |  ");
    println!("  {:<22} {}", "手札", header);
    let sep_len = 22 + 2 + actions.len() * 18;
    println!("  {}", "-".repeat(sep_len));
}

fn main() {
    let config = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };

    let board: Vec<Card> = ["Td", "9d", "6h"]
        .iter()
        .map(|s| Card::parse(s).unwrap())
        .collect();

    let oop_range_str =
        "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    println!("=== コンボ別戦略詳細 — ボード Td9d6h ===");
    println!("OOP (BB): {}", oop_range_str);
    println!("IP (BTN): {}", ip_range_str);
    println!();

    // ── トレーナー初期化・学習 ────────────────────────────────────────────────
    let iterations = 2000;
    println!("[1] トレーナー初期化 + {} 反復学習中...", iterations);
    let mut trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(config),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board.clone(),
    );
    trainer.train(iterations);
    println!("    → 完了");
    println!();

    // ── アクション一覧を取得 ──────────────────────────────────────────────────
    let oop_actions_root = trainer.postflop.legal_actions(&[]);
    let ip_actions_after_check = trainer.postflop.legal_actions(&[Action::Check]);
    let ip_actions_after_bet75 = trainer.postflop.legal_actions(&[Action::Bet(BetSize::Pot75)]);

    println!(
        "OOP ルートアクション: {}",
        oop_actions_root.iter().map(action_name).collect::<Vec<_>>().join(", ")
    );
    println!(
        "IP アクション (vs Check): {}",
        ip_actions_after_check.iter().map(action_name).collect::<Vec<_>>().join(", ")
    );
    println!(
        "IP アクション (vs Bet75): {}",
        ip_actions_after_bet75.iter().map(action_name).collect::<Vec<_>>().join(", ")
    );
    println!();

    // ─────────────────────────────────────────────────────────────────────────
    // [A] OOP ルートノード — コンボ別戦略
    // ─────────────────────────────────────────────────────────────────────────
    println!("=== [A] OOP ルートノード コンボ別戦略 ===");
    println!("  (ボード: Td 9d 6h)");
    println!();
    print_table_header(&oop_actions_root);

    // 強いバリュー
    println!("  --- 強いバリュー ---");
    let showcase_oop: Vec<(&str, &str, &str)> = vec![
        ("TT (Th Tc) セット",        "Th", "Tc"),
        ("TT (Td Ts) セット別スーツ", "Td", "Ts"),
        ("99 (9h 9c) セット",         "9h", "9c"),
        ("87s (8h 7h) ストレート",    "8h", "7h"),
        ("87s (8d 7d) ストレート♦",  "8d", "7d"),
        ("T9s (Th 9h) ツーペア",      "Th", "9h"),
    ];
    for (label, c1, c2) in &showcase_oop {
        print_combo_strategy(label, c1, c2, &oop_actions_root, &trainer, &[], true, &board);
    }

    // 中程度のハンド
    println!("  --- 中程度のハンド ---");
    let showcase_oop_mid: Vec<(&str, &str, &str)> = vec![
        ("QQ (Qh Qs) オーバーペア",     "Qh", "Qs"),
        // AA は OOP (BB) レンジ外のため AQs を表示
        ("AQs (Ah Qh) TP+バックドア",   "Ah", "Qh"),
        ("ATs (Ah Th) TP+バックドアFD", "Ah", "Th"),
        ("JTs (Jh Th) FD+SD",           "Jh", "Th"),
    ];
    for (label, c1, c2) in &showcase_oop_mid {
        print_combo_strategy(label, c1, c2, &oop_actions_root, &trainer, &[], true, &board);
    }

    // 弱いハンド
    println!("  --- 弱いハンド ---");
    let showcase_oop_weak: Vec<(&str, &str, &str)> = vec![
        // OOP レンジに AKo は含まれないため AQo を代わりに使用
        ("AQo (Ah Qc) ノーペア高カード", "Ah", "Qc"),
        ("22 (2h 2c) 低いペア",           "2h", "2c"),
    ];
    for (label, c1, c2) in &showcase_oop_weak {
        print_combo_strategy(label, c1, c2, &oop_actions_root, &trainer, &[], true, &board);
    }

    println!();

    // ─────────────────────────────────────────────────────────────────────────
    // [B] IP ルートノード (OOP Check 後) — コンボ別戦略
    // ─────────────────────────────────────────────────────────────────────────
    println!("=== [B] IP ルートノード (OOP Check 後) コンボ別戦略 ===");
    println!("  (ボード: Td 9d 6h — OOP は Check を選択したと仮定)");
    println!();
    print_table_header(&ip_actions_after_check);

    let history_check = vec![Action::Check];

    // 強いバリュー
    println!("  --- 強いバリュー ---");
    let showcase_ip_strong: Vec<(&str, &str, &str)> = vec![
        ("TT (Th Tc) セット",          "Th", "Tc"),
        ("TT (Td Ts) セット別スーツ",  "Td", "Ts"),
        ("AA (Ah Ad) オーバーペア最強", "Ah", "Ad"),
        ("ATs (Ah Th) ナッツFD+TP",    "Ah", "Th"),
    ];
    for (label, c1, c2) in &showcase_ip_strong {
        print_combo_strategy(label, c1, c2, &ip_actions_after_check, &trainer, &history_check, false, &board);
    }

    // 中程度
    println!("  --- 中程度のハンド ---");
    let showcase_ip_mid: Vec<(&str, &str, &str)> = vec![
        ("KQs (Kh Qh) バックドア",   "Kh", "Qh"),
        ("JTs (Jh Th) FD+SD",        "Jh", "Th"),
        ("QJs (Qh Jh) FD+ガットショット", "Qh", "Jh"),
        ("87s (8h 7h) ストレート",    "8h", "7h"),
    ];
    for (label, c1, c2) in &showcase_ip_mid {
        print_combo_strategy(label, c1, c2, &ip_actions_after_check, &trainer, &history_check, false, &board);
    }

    // 弱いハンド
    println!("  --- 弱いハンド ---");
    let showcase_ip_weak: Vec<(&str, &str, &str)> = vec![
        ("AKo (Ah Kc) ノーペア高カード", "Ah", "Kc"),
        ("AKo (As Kd) ノーペア高カード", "As", "Kd"),
    ];
    for (label, c1, c2) in &showcase_ip_weak {
        print_combo_strategy(label, c1, c2, &ip_actions_after_check, &trainer, &history_check, false, &board);
    }

    println!();

    // ─────────────────────────────────────────────────────────────────────────
    // [C] 全コンボ平均戦略 (参考: srp_flop.rs と同様の集計)
    // ─────────────────────────────────────────────────────────────────────────
    println!("=== [C] 参考: 全コンボ平均戦略 ===");

    fn aggregate(strats: &[(usize, Vec<f64>)]) -> Vec<f64> {
        if strats.is_empty() { return vec![]; }
        let na = strats[0].1.len();
        let n = strats.len() as f64;
        let mut sums = vec![0.0f64; na];
        for (_, s) in strats { for (a, &v) in s.iter().enumerate() { sums[a] += v; } }
        sums.iter().map(|&s| s / n).collect()
    }

    let oop_strats_agg = aggregate(&trainer.oop_strategy(&[]));
    println!("OOP ルートノード ({} コンボ平均):", trainer.oop_strategy(&[]).len());
    for (a, &f) in oop_actions_root.iter().zip(oop_strats_agg.iter()) {
        let bar = "#".repeat((f * 40.0) as usize);
        println!("  {:>8}: {:5.1}%  |{:<40}|", action_name(a), f * 100.0, bar);
    }

    println!();
    let ip_strats_agg = aggregate(&trainer.ip_strategy(&[Action::Check]));
    let ip_count = trainer.ip_strategy(&[Action::Check]).len();
    println!("IP (vs OOP Check) ({} コンボ平均):", ip_count);
    for (a, &f) in ip_actions_after_check.iter().zip(ip_strats_agg.iter()) {
        let bar = "#".repeat((f * 40.0) as usize);
        println!("  {:>8}: {:5.1}%  |{:<40}|", action_name(a), f * 100.0, bar);
    }

    println!();

    // EV
    let ev = trainer.expected_value();
    println!("OOP (BB) 期待値: {:+.3} chips (starting_pot=10 基準)", ev);
    println!();
    println!("=== 完了 ===");
}
