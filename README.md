# rust-error-lab

自分がRustのエラー処理を学ぶためのラボです。
Todo CLIツールを0から作ることを想定し、徐々にエラー処理戦略を変えていきます。

## 進め方

以下の順にcommitを積み重ねていきます。各段階にはgit tagを打ちます。

1. **`step-1-panic`** — `panic!()`のみでエラー処理
2. **`step-2-anyhow`** — `anyhow::Error`を使用してエラー処理
3. **`step-3-thiserror`** — `thiserror::Error`を使用してエラー処理
4. **`step-4-refactor`** — 冗長性を除去してみる
5. **`step-5-downcast`** — downcastも使用してみる

```sh
# 各段階のコードを確認する
git checkout step-1-panic
```

## 参考資料
- [Joe Duffy — "The Error Model"](https://joeduffyblog.com/2016/02/07/the-error-model/) — Bug / Recoverable / Fatal のエラー分類
- [matklad — "The Second Great Error Model Convergence"](https://matklad.github.io/2025/12/29/second-error-model-convergence.html) — Go, Rust, Swift, Zigのエラーモデルの収束

