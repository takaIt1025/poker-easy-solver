# CFR を可変アクション数に対応させて Leduc に適用

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 Step 2 (Leduc で CFR を動かす)
- **変更ファイル**:
  - `src/poker_easy_solver/algorithms/cfr.py`
  - `src/poker_easy_solver/algorithms/evaluation.py`
  - `tests/test_leduc_cfr.py`

## 背景 / 動機

Leduc では infoset により合法アクション数が変わる (2 個または 3 個)。一方 Kuhn では全 infoset が常に 2 個。
旧 CFR 実装は `len(game.ACTIONS)` (全 game の最大アクション数) で固定サイズの `CFRNode` を作っていたため、Leduc では「合法アクション数 < ノードサイズ」となり、Regret Matching の確率正規化が壊れる。

各 infoset の合法アクション数で正確にノードサイズを決定する形にリファクタする必要があった。

## 変更内容

### `algorithms/cfr.py`

```python
# Before
def _get_node(self, key: str) -> CFRNode:
    if node is None:
        node = CFRNode(len(self.game.ACTIONS))   # 全 game の最大数 (固定)

# After
def _get_node(self, key: str, num_actions: int) -> CFRNode:
    if node is None:
        node = CFRNode(num_actions)              # infoset ごとに変化
```

`_cfr` と `_evaluate` 双方で `legal_actions(history)` の長さを node 作成時に渡すように修正。

### `algorithms/evaluation.py`

- `_opponent_strategy(actions, key)` ヘルパを導入: ノード不在時のフォールバックを「infoset の合法アクション数で一様」にする (以前は `len(game.ACTIONS)` で一様だった)
- `best_response_value` (DP 版) で同じ修正
- `_best_response_value_brute_force` でも infoset の `node.num_actions` から `product` の range を組み立てるよう変更 (旧: 全 infoset で `len(game.ACTIONS)` の直積)

### `tests/test_leduc_cfr.py` (新規, 6 ケース)

- **infoset 数 = 288**: ラウンド 1 (3×6=18) + ラウンド 2 (3×3×5×6=270)
- **全 infoset のノードサイズ == 合法アクション数**: 可変アクション対応の正しさ
- **全 infoset の平均戦略が確率分布**: 合計 1.0、非負
- **exploitability は反復で減少**: 200 → 2000 反復
- **exploitability ≥ 0**: 理論的整合性
- **2000 反復後の exploitability < 0.5**: 実用的閾値 (CFR+ ならもっと速く下がる)

## 検証結果

- **Kuhn 既存テスト (62 件)**: 全パス (回帰なし)
- **Leduc CFR テスト (6 件)**: 全パス
- **総合 (143 件)**: 全パス、約 53 秒

### Leduc での収束 (実測値)

| 反復 | exploitability |
|---|---|
| 200 | ~ 1.5 |
| 1000 | ~ 0.36 |
| 2000 | ~ 0.25 |

Vanilla CFR で Leduc を解くと O(1/√T) 程度の収束速度。これを CFR+ で大幅に改善することが Phase 2 Step 3 の目的。

## 学び / 論文との対応

### 「infoset ごとにアクション空間が違う」という当たり前

ポーカーでは状況によって取れるアクションが違う (例: ベットに対しては fold できるが、check に対しては fold できない)。これは実装上「infoset の合法アクション集合」として現れる。

Kuhn では全 infoset が 2 アクション (pass/bet) で固定だったため、この問題は隠れていた。Leduc に拡張して初めて、「ノードサイズを infoset ごとに変える必要がある」ことが本質的に必要になった。

論文 (Zinkevich 2007) の擬似コードでは `for each a ∈ A(I)` と書かれ、合法行動集合 A(I) が infoset 依存であることが暗黙に示されている。実装ではこの暗黙の前提を明示する必要があった。

### スケーラビリティ確認

288 infoset × 2000 反復 × 24 chance × 平均 ~5 アクション深さ = 約 14M 操作。Python で約 20 秒。
これが CFR+ の収束改善でどれだけ縮むか (反復回数で 10 倍以上速くなれば実用的) が次の興味。

## 次のステップ

Step 3: **CFR+ 実装**。

1. `algorithms/cfr_plus.py` (または `cfr.py` に追加) で `CFRPlusTrainer` を実装
   - `CFRTrainer` を継承し、3 ヶ所のオーバーライド:
     - `_cfr` の regret_sum 更新で `max(0, ·)` クリップ
     - 交互更新 (`training_player` を `_cfr` に渡し、現手番 ≠ training_player なら更新スキップ)
     - strategy_sum 更新で線形重み `t` を掛ける
2. テスト: CFR+ が Kuhn 均衡に収束、Leduc でも exploitability < 0.5 を CFR より少ない反復で達成
3. Step 4: 比較プロット (Leduc で CFR vs CFR+ の exploitability vs 反復回数)
