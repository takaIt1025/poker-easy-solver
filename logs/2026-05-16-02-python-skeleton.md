# Python プロジェクトスケルトン作成

- **日付**: 2026-05-16
- **関連Phase**: Phase 1 開始準備
- **変更ファイル**: `pyproject.toml`, `.python-version`, `.gitignore`, `src/poker_easy_solver/__init__.py`, `tests/__init__.py`

## 背景 / 動機

Phase 1 (Kuhn Poker + Vanilla CFR) の実装に入る前に、Python パッケージとしての最低限のスケルトンを用意する必要があった。

長期プロジェクトで Phase 2-3 へ拡張していくため、最初から:

- パッケージとして editable install できる
- pytest / ruff の dev ツールチェーンが揃う
- src レイアウトで意図しない import を防ぐ

の3点を満たす構成にした。

## 変更内容

### 構成

```
poker-easy-solver/
├── pyproject.toml              # PEP 621 準拠、hatchling ビルド
├── .python-version             # 3.13 (ローカル環境に合わせる)
├── .gitignore                  # Python 標準 + artifacts/, *.npy 等
├── src/
│   └── poker_easy_solver/
│       └── __init__.py         # __version__ = "0.1.0"
└── tests/
    └── __init__.py             # 空
```

### 依存

- **本体**: `numpy` (CFR の vectorize 用), `matplotlib` (収束プロット用)
- **dev**: `pytest`, `ruff`

### 設計判断

- **src レイアウト採用**: 開発中の checkout を誤って import する事故を防ぐため。Phase 3 で Rust 移植する際にも、Python パッケージ境界が明確で切り出しやすい。
- **`requires-python = ">=3.12"`**: 構造的パターンマッチや型システムの恩恵を活かす。ローカルは 3.13.3。
- **build-system に hatchling**: 単純で依存が軽い。`setuptools` よりも設定が宣言的。
- **ruff の lint ルール**: E/F/I/B/UP/SIM。学習プロジェクトでもコード品質を最低限担保。
- **`uv` 未導入**: ローカルに `uv` がないため、まずは標準 `venv` + `pip` で動く構成にした。PEP 621 準拠なので将来 `uv` を導入してもそのまま動く。

## 動作確認

```bash
python3 -m venv .venv
.venv/bin/pip install -e ".[dev]"
.venv/bin/pytest -q
# → "no tests ran in 0.00s" (テスト未追加なので正常)
.venv/bin/python -c "import poker_easy_solver; print(poker_easy_solver.__version__)"
# → 0.1.0
```

editable install と import が動作することを確認。

## 学び / 論文との対応

スケルトン作成のためコードの学術的内容はまだなし。次のログから Zinkevich 2007 (Vanilla CFR) の数式とコードの対応を残す。

## 次のステップ

Phase 1 本体の着手:

1. Kuhn Poker のゲーム木を表現するデータ構造 (`src/poker_easy_solver/games/kuhn.py`)
2. Vanilla CFR の実装 (`src/poker_easy_solver/algorithms/cfr.py`)
3. 学習スクリプト (`scripts/train_kuhn.py` または `cli.py`)
4. 収束テスト (`tests/test_kuhn_cfr.py`) で既知のナッシュ均衡値に収束することを検証
5. 収束プロットと、得られた均衡戦略の解釈をログに残す
