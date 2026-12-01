| NN | app commit | build | transcript | ran | expected | seen | result |
|---|---|---|---|---|---|---|---|
| 01 | 34a64d5f2f6cf549ccb9ccf6dc13d986aa171919 | target/release/textstat with APP_COMMIT set | 01-broken-pipe-fail.md | longest with a reader that stops after 20 bytes and with a reader closed before launch | Quiet exit in both cases | Both exited 101 with a broken-pipe panic | fail |
