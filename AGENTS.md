# Piccolo copilot instructions

## Project summary

Piccolo is an experimental, stackless Lua interpreter implemented in Rust. It aims for practical PUC-Rio Lua compatibility while providing safe Rust/Lua bindings, bounded execution, garbage collection, and incremental return of control to Rust.

The workspace contains:
- `src/`: the core `piccolo` crate.
- `util/`: the optional `piccolo-util` helper crate.
- `tests/`: Rust integration tests and Lua compatibility scripts.
- `examples/`: compiler, executor, and REPL examples.
- `.circleci/config.yml`: the CI reference for formatting, builds, tests, and Miri.

Consult `README.md` for design goals and known limitations, and `COMPATIBILITY.md` before changing or documenting Lua standard-library behavior.

## Build, test, and formatting

Use `just` for the repository task shortcuts:

```bash
just             # List available recipes
just fmt-check
just build
just test
just test-target callback
just test-one callback tail_call_trivial_callback
just clippy
just miri
just ci
```

Run all workspace checks from the repository root:

```bash
cargo fmt --all -- --check
cargo build --workspace --all-targets --all-features
cargo test --workspace --all-features
```

Useful focused commands:

```bash
cargo test --test callback
cargo test --test callback tail_call_trivial_callback
cargo test --test scripts test_scripts
cargo test --test goldenscripts test_goldenscripts
cargo test --package piccolo-util
cargo run --example interpreter
```

The `cargo test --test <target> <test_name>` form runs one test in one integration-test target. `cargo test --test scripts test_scripts` runs the Lua script suite; `tests/scripts-wishlist/` contains non-required scripts and its failures are reported but do not fail `test_scripts`.

Examples:

```bash
cargo run --example interpreter -- --repl
cargo run --example compiler
cargo run --example execute
```

The Nix development shell provides Rust, rust-analyzer, cargo-edit, and Lua 5.4:

```bash
nix develop
```

CI additionally runs tests under nightly Miri:

```bash
cargo +nightly miri test --workspace --tests --all-features -- --skip scripts
```

For PUC-Rio Lua cross-checking, `tests/test-prlua.sh` expects PUC-Rio Lua 5.4 on `PATH`.

## Architecture

### Lua state, GC arena, and execution

`Lua` in `src/lua.rs` owns the `gc-arena` root arena. GC-branded values are only usable inside `Lua::enter`/`try_enter` calls through `Context<'gc>`.

- `Lua::enter` mutates the arena and runs a Rust closure.
- `Lua::try_enter` is the fallible variant and converts Lua/GC errors into `ExternError`.
- `Lua::execute` drives an already stashed executor and converts return values.
- `Lua::finish` advances an executor until it finishes or reaches a stopped state.
- `Context` exposes globals, the registry, the string interner, and the mutation handle.

GC values must not escape a call to `Lua::enter`. Use `Stashable`/`Stashed*` types (`ctx.stash` and `ctx.fetch`) to keep values across arena entry boundaries.

### Stackless executor and threads

The execution stack is implemented by `Executor`, `Thread`, and frame state rather than Rust call nesting:
- `src/thread/executor.rs` drives networks of threads.
- `src/thread/thread.rs` represents Lua coroutine state and frame state.
- `src/thread/vm.rs` executes bytecode instructions.
- `src/fuel.rs` bounds execution and callback work.

`Executor::step` is the low-level driver. It takes `Fuel` and periodically returns control to Rust. Do not nest executors or call an executor reentrantly from a callback that it is already driving. Use callback sequences or `Execution` APIs for nested Lua work.

Thread modes include stopped, normal, result, suspended, waiting, and running. Result values must be taken through the appropriate thread/executor API before reuse.

### Compiler pipeline

Lua source is processed in `src/compiler/`:
1. `lexer.rs` produces tokens.
2. `parser.rs` builds the Lua syntax tree.
3. `register_allocator.rs` assigns registers and scope resources.
4. `compiler.rs` emits `CompiledPrototype` bytecode.
5. `closure.rs` converts compiled prototypes into GC-managed function prototypes and closures.
6. `thread/vm.rs` interprets bytecode operations from `src/opcode.rs`.

Changes to syntax or code generation usually require coordinated updates across lexer/parser/register allocation/compiler and Lua script tests.

### Values and Rust/Lua binding

Core types are `Value`, `Table`, `String`, `Closure`, `Function`, `UserData`, `Callback`, and `Sequence`:
- `src/value.rs` and `src/types.rs` define runtime values and type helpers.
- `src/conversion.rs` and `src/stack.rs` provide argument/result conversion through Lua stacks.
- `src/callback.rs` is the immediate callback and sequenced callback API.
- `src/async_callback.rs` adapts Rust async blocks to `Sequence` with stashed values and a shadow stack.
- `src/userdata.rs` provides GC-aware userdata and safe downcasting.
- `src/meta_ops.rs` implements metamethod dispatch.

Callbacks receive `Context`, `Execution`, and `Stack`; they should return `CallbackReturn` or a `Sequence` rather than executing nested `Executor`s.

For async sequences, capture GC-branded values only through `Locals`; Rust future state is not collectible directly. All awaited work inside the sequence should use `AsyncSequence` methods.

### Standard library

`src/stdlib/` implements Lua libraries. `Lua::empty` loads no library, `Lua::core` loads base/coroutine/math/string/table, and `Lua::full` also loads I/O. Keep stdlib status and behavior aligned with `COMPATIBILITY.md`.

## Code conventions and invariants

- Most GC-managed structures derive `gc_arena::Collect`. Use `#[collect(no_drop)]` for GC types that must not run `Drop`, and `#[collect(require_static)]` for fields that intentionally contain only non-GC/static Rust data.
- Passing `Context<'gc>` provides the mutation handle. Use `&ctx` or `ctx.mutation()` where the gc-arena mutation API expects `&Mutation<'gc>`.
- Keep public and crate-level APIs safe: low-level unsafe code is isolated behind the GC and callback abstractions.
- Preserve `Value` as compact and copyable. Prefer existing conversion and stack APIs over ad hoc value packing.
- Fuel is approximate VM instruction work. Variable-cost operations and callbacks should consume fuel and large allocations should update GC metrics so execution remains bounded.
- Table behavior is sensitive: use the existing `Table`/`RawTable` abstractions and preserve hash/raw-table conventions when changing table storage or iteration.
- Compiler and VM changes should maintain source line mappings and register/upvalue descriptors.
- Tail calls, coroutine suspension/resumption, upvalues, and metamethod calls cross several frame types. Verify them with callback and Lua script tests, not only unit tests.
- Integration tests commonly compile Lua in `lua.try_enter`, stash an `Executor`, then drive it with `lua.execute::<T>()`. Follow this pattern when tests need to bridge GC lifetimes.
- Lua test files are grouped into required `tests/scripts/*.lua` and non-required `tests/scripts-wishlist/*.lua`; goldenscript files in `tests/goldenscripts/*.lua` encode expected output or compile-error behavior in their prelude.
