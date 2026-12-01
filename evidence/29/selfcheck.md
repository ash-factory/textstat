| NN | app commit | build | transcript | ran | expected | seen | result |
|---|---|---|---|---|---|---|---|
| 01 | 01e5ccc532d4bc13113cfcf9debc152c691f9cfe | target/release/textstat with APP_COMMIT set | 01-output-errors-fail.md | Short pipelines, long greeting with early reader close, and full stdout or stderr | Quiet pipe exits and one diagnostic for full streams | Exit 101 on reproducible broken pipes and full streams except longest's result | fail |
