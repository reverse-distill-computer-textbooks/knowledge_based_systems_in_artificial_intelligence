# Run the teaching labs

```sh
python3 examples/python/conjecture.py --test
rustc --edition=2021 -D warnings --test examples/rust/conjecture.rs -o /tmp/kbs-conjecture-test
/tmp/kbs-conjecture-test
rustc --edition=2021 -D warnings examples/rust/conjecture.rs -o /tmp/kbs-conjecture
/tmp/kbs-conjecture
python3 examples/python/refinement.py --test
rustc --edition=2021 -D warnings --test examples/rust/refinement.rs -o /tmp/kbs-refinement-test
/tmp/kbs-refinement-test
rustc --edition=2021 -D warnings examples/rust/refinement.rs -o /tmp/kbs-refinement
/tmp/kbs-refinement
```

These bounded models isolate parts of discovery and rule editing; neither reproduces a historical program.
