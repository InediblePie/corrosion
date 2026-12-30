# Design notes

Choices and things to keep in mind for future development.
**Decided** is the intended design. **Proposed** was suggested but not yet confirmed.
Nothing about the parser or modules is implemented yet.

## Language goals (decided)

- Functions are first-class values, stored in variables.
- Imported files are first-class values holding that file's variables and functions:
  ```
  let Module = import "module.crs";
  Module.some_func();
  ```

## Lexer (current behavior)

- It is an iterator over `Result<Token, LexerError>`.
- A syntax error is returned as `Some(Err(..))`. Every call after that returns `None`.
- So the parser must pass the `Err` on, or it will look like a normal end of source.
- Reporting several errors at once would need lexer error recovery (not needed yet).

## Parser (decided)

- An iterator that takes the lexer iterator and yields one top-level statement's syntax tree at a time.
- Running a file: collect every statement first, so syntax errors are caught before anything runs.
- REPL: parse and run one piece of input at a time.

### Parser details (proposed)

- Stop after the first error.
- `ParseError` variants: `Lex`, `UnexpectedEof`, `UnexpectedToken`.
- REPL: on `UnexpectedEof`, keep the input buffered and ask for another line.
  Parse the whole buffer successfully before running any of it, and keep the same runtime between inputs.

## Modules (proposed)

- A file is read, parsed and run when execution reaches its `import`.
- Top-level code runs once, on first import. Later imports share the same module object.
- Cache by canonical path, resolving relative paths from the importing file.
- Circular imports are an error: mark a module `Loading` in the cache *before* running it.
  The entry file goes in the cache too.
- Functions see their own module's scope, not the caller's.
  Scopes live in the garbage-collected heap (see Runtime memory), so cycles get collected.
- `is_main` is defined in each module's scope: `true` for the file being run, `false` for imports.

## Runtime memory

### Goals (decided)

- The runtime has real garbage collection and memory allocation for its data.
- A little `unsafe` Rust is acceptable for speed or ease.

### Collector design (proposed)

- A hand-written mark-and-sweep collector. No `unsafe` to start with.
- Values refer to heap objects by handle, `GcRef { index, generation }`, not by pointer.
- The heap is a `Vec` of slots plus a free list. Strings, arrays, structs, functions and scopes live in it.
  Rust's allocator still provides the memory; the collector decides when it is released.
- Mark from the roots using a worklist, not recursion.
- Sweep frees unmarked slots, bumps their generation and adds them to the free list,
  so a stale handle fails loudly.

### Things to keep in mind

- Roots: the global scope, the module cache, the scope of every active call,
  and an explicit stack of temporaries.
- The collector can't see Rust locals. In `make_a() + make_b()`, the first result must be
  on the temporary stack while the second call runs.
- At first, collect only between statements, once the object count passes a threshold.
- In tests, collect before every statement to expose missing roots.
- Switch to raw pointers only if profiling points at the heap. A missed root would then be a use-after-free.
- Alternative to writing the collector: the `gc` or `gc-arena` crates.

## Open questions

- Can importers assign to a module's variables (`a.counter += 1`), or are modules read-only from outside?

## To do before the parser

- Add `import` as a keyword (it currently lexes as an identifier).
- Add `==` and `!=` (`==` currently lexes as two `Equals`; `!` is an unexpected character).
