The release build used commit `34a64d5f2f6cf549ccb9ccf6dc13d986aa171919`.
In a temporary directory, `long.txt` contained `short ` followed by 200,000
copies of `x` and an LF. The file `f` contained `猫猫猫`, an em space, and
`Pear! fig`. For the second run, the pipe's read end was closed before launch.

```text
longest long.txt | head -c 20: textstat exit=101, head stdout=b'xxxxxxxxxxxxxxxxxxxx'
textstat stderr=b"\nthread 'main' (14193) panicked at /rustc/59807616e1fa2540724bfbac14d7976d7e4a3860/library/std/src/io/stdio.rs:1165:9:\nfailed printing to stdout: Broken pipe (os error 32)\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
longest f with pipe reader closed before launch: textstat exit=101
textstat stderr=b"\nthread 'main' (14195) panicked at /rustc/59807616e1fa2540724bfbac14d7976d7e4a3860/library/std/src/io/stdio.rs:1165:9:\nfailed printing to stdout: Broken pipe (os error 32)\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
```
