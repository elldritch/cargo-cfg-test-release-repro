# `cfg!(test)` is broken in `build.rs`

Try it for yourself!

```bash
$ cargo run --quiet
🧐 This is a debug build!
❌ Not a test!
RELEASE_MODE=debug
TEST_MODE=no

$ cargo run --quiet --release
👷 Production build here!
❌ Not a test!
RELEASE_MODE=production
TEST_MODE=no

# Notice the inconsistency here! `cfg!(test)` thinks it's a test when invoked in
# the test code, but not in `build.rs`!
$ cargo test --quiet -- --nocapture

running 1 test
🧐 This is a debug build!
✅ Hello, I'm a test!
RELEASE_MODE=debug
TEST_MODE=no
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


$ cargo test --quiet --release -- --nocapture

running 1 test
👷 Production build here!
✅ Hello, I'm a test!
RELEASE_MODE=production
TEST_MODE=no
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


```
