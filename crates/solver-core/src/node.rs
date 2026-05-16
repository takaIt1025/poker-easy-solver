//! 1 情報集合分の累積後悔と累積戦略を保持するノード。
//!
//! Python 側の `CFRNode` (algorithms/cfr.py) と同等。

/// 1 情報集合分の状態を保持する。
#[derive(Debug, Clone)]
pub struct CFRNode {
    pub regret_sum: Vec<f64>,
    pub strategy_sum: Vec<f64>,
}

impl CFRNode {
    /// 全てゼロで初期化する。
    pub fn new(num_actions: usize) -> Self {
        Self {
            regret_sum: vec![0.0; num_actions],
            strategy_sum: vec![0.0; num_actions],
        }
    }

    /// このノードのアクション数。
    pub fn num_actions(&self) -> usize {
        self.regret_sum.len()
    }

    /// Regret Matching: 正の累積後悔に比例した混合戦略。
    ///
    /// 全行動の正後悔が 0 の場合は一様分布。
    pub fn current_strategy(&self) -> Vec<f64> {
        let positive: Vec<f64> = self.regret_sum.iter().map(|&r| r.max(0.0)).collect();
        let total: f64 = positive.iter().sum();
        if total > 0.0 {
            positive.iter().map(|&r| r / total).collect()
        } else {
            let n = self.num_actions();
            vec![1.0 / n as f64; n]
        }
    }

    /// 累積戦略を正規化した平均戦略 (収束対象)。
    pub fn average_strategy(&self) -> Vec<f64> {
        let total: f64 = self.strategy_sum.iter().sum();
        if total > 0.0 {
            self.strategy_sum.iter().map(|&s| s / total).collect()
        } else {
            let n = self.num_actions();
            vec![1.0 / n as f64; n]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_node_returns_uniform_strategy() {
        let n = CFRNode::new(3);
        let s = n.current_strategy();
        assert_eq!(s.len(), 3);
        for p in &s {
            assert!((p - 1.0 / 3.0).abs() < 1e-12);
        }
    }

    #[test]
    fn positive_regrets_proportional_strategy() {
        let mut n = CFRNode::new(3);
        n.regret_sum = vec![1.0, 3.0, 0.0];
        let s = n.current_strategy();
        assert!((s[0] - 0.25).abs() < 1e-12);
        assert!((s[1] - 0.75).abs() < 1e-12);
        assert!((s[2] - 0.0).abs() < 1e-12);
    }

    #[test]
    fn negative_regrets_clipped_in_strategy() {
        let mut n = CFRNode::new(3);
        n.regret_sum = vec![-5.0, 2.0, -1.0];
        let s = n.current_strategy();
        // 正の後悔は 2.0 のみ → 戦略は (0, 1, 0)
        assert!((s[0] - 0.0).abs() < 1e-12);
        assert!((s[1] - 1.0).abs() < 1e-12);
        assert!((s[2] - 0.0).abs() < 1e-12);
    }

    #[test]
    fn average_strategy_normalizes() {
        let mut n = CFRNode::new(2);
        n.strategy_sum = vec![3.0, 7.0];
        let s = n.average_strategy();
        assert!((s[0] - 0.3).abs() < 1e-12);
        assert!((s[1] - 0.7).abs() < 1e-12);
    }
}
