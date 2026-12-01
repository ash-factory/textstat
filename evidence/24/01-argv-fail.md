The base release build identified itself as `textstat 525da950b321a757891161db8d27d13f02d2b251`.
In a new directory, a file named `bad\xff.txt` (with a literal byte FF) contained `hello worldish` followed by LF.
The output below uses Python byte-string notation.

```text
[b'longest', b'bad\xff.txt'] -> exit 101, stdout b'', stderr b'\nthread \'main\' (32247) panicked at /rustc/59807616e1fa2540724bfbac14d7976d7e4a3860/library/std/src/env.rs:864:51:\ncalled `Result::unwrap()` on an `Err` value: "bad\\xFF.txt"\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n'
[b'count', b'bad\xff.txt'] -> exit 101, stdout b'', stderr b'\nthread \'main\' (32248) panicked at /rustc/59807616e1fa2540724bfbac14d7976d7e4a3860/library/std/src/env.rs:864:51:\ncalled `Result::unwrap()` on an `Err` value: "bad\\xFF.txt"\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n'
```
