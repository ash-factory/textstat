| NN | app commit | build | transcript | ran | expected | seen | result |
|---|---|---|---|---|---|---|---|
| 01 | b3b3699b8e906bec709431db3238550e9ec1cfdf | bin=target/debug/textstat commit=b3b3699b8e906bec709431db3238550e9ec1cfdf | 01-usage-pass.md | Version, no arguments, and --help in an empty directory on debug and release builds | Version identifies the build. Both usage calls exit 2 with empty stdout and one stderr line listing longest | Version, exit codes, and both streams matched on both builds | pass |
