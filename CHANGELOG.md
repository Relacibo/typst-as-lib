# Changelog

## [0.18.1] - 2026-12-24

- Fixed a panic when an invalid entry path (one that escapes the root or contains a backslash) is passed to `compile`, `compile_with_input` or `with_world`. They now return `TypstAsLibError::TypstFile`; for `world_builder`, the error is returned by `TypstWorldBuilder::build` (fixes https://github.com/Relacibo/typst-as-lib/issues/71).
- Added `IntoFileId::try_into_file_id`, a fallible variant of `into_file_id`. It has a default implementation, so existing implementations of the trait keep compiling.
- Documented that `main_file`, `with_static_source_file_resolver` and `with_static_file_resolver` panic on invalid path strings.

## [0.18.0] - 2026-11-17

- **Breaking:** `TypstAsLibError::TypstSource` now carries `diagnostic::SourceDiagnostics` instead of a raw `EcoVec<SourceDiagnostic>`. Its `Display` is a human-readable report with file/line/column locations, traceback and hints; locations can also be resolved individually via `SourceDiagnostics::location`, without a world. The raw diagnostics stay accessible through `Deref<Target = [SourceDiagnostic]>`. `SourceDiagnostics::new` is public, so users of `with_world` can wrap warnings the same way. The `From<EcoVec<SourceDiagnostic>>` impl for `TypstAsLibError` was removed. (https://github.com/Relacibo/typst-as-lib/pull/53 by lukas-loering, fixes https://github.com/Relacibo/typst-as-lib/issues/19)

## [0.17.1] - 2026-11-17

- Added time providers for `datetime.today()`: new module `time` with the `TimeProvider` trait, `SystemTimeProvider` (default) and `FixedTimeProvider`. The provider is set on the engine via `TypstTemplateEngineBuilder::time_provider`, is queried once per compilation and used by every compilation method. `TypstWorldBuilder::with_fixed_time` overrides it for a single compilation. The public API uses `std::time::SystemTime`; chrono is no longer a dependency (the `time` crate is used internally). `Arc<T>` and `Box<T>` implement `TimeProvider` via blanket impls, so shared clocks (e.g. steerable test clocks) can be passed with `Arc::clone`.
- Fixed `World::today()`: offsets containing minutes/seconds are now fully applied (previously truncated to whole hours), negative offsets are applied correctly, and out-of-range offsets no longer panic the host — `World::today` returns `None` and Typst reports a normal compile error.
- Building the world no longer panics when a `TimeProvider` returns a time outside the range supported by the `time` crate (years -9999 to 9999); `datetime.today()` then reports the normal error.
- Added blanket impl `FileResolver for Arc<T>`, so resolvers (e.g. one shared package cache) can be used across multiple engines.

## [0.17.0] - 2026-10-07

- **Breaking:** `TypstTemplateEngineBuilder::comemo_evict_max_age` now takes ownership of `self` and returns `Self`, consistent with the other builder methods. Code that chained this method after another builder call no longer fails to compile with "cannot move out of a mutable reference" (https://github.com/Relacibo/typst-as-lib/pull/58 by ta-vroom).

## [0.16.0] - 2026-06-23

- Updated `typst`, `typst-kit` and related dependencies to 0.15.
- **Breaking:** `typst-kit` renamed feature `fonts` → `scan-fonts` and `embed-fonts` → `embedded-fonts`. The `typst-kit-fonts` and `typst-kit-embed-fonts` features of this crate forward to these renamed features accordingly.
- **Breaking:** `typst-kit` removed the `Fonts::searcher()` builder API. Font loading now uses standalone functions (`typst_kit::fonts::embedded`, `typst_kit::fonts::system`, `typst_kit::fonts::scan`). `FontEnum::FontSlot` has been replaced with `FontEnum::FontPath`.
- **Breaking:** `typst::compile` now requires `Doc: Output` instead of `Doc: Document`. The `Doc` generic bound on `compile` / `compile_with_input` has been updated accordingly.
- **Breaking:** `typst::syntax::FileId::new` signature changed — now takes a `RootedPath` instead of `(Option<PackageSpec>, VirtualPath)`.
- **Breaking:** `World::today` now takes `Option<typst::foundations::Duration>` instead of `Option<i64>`.

## [0.15.5] - 2026-05-29

- Made `TypstWorld` public, enabling direct access to the Typst world.
- Added `world_builder` method to `TypstEngine<TypstTemplateCollection>` and `TypstEngine<TypstTemplateMainFile>`.
  Returns a public `TypstWorldBuilder` — call `.with_inputs(dict)` optionally, then `.build()`.
  The caller is responsible for driving compilation and managing `comemo` cache eviction.
- Added `with_world` method to both engine variants.
  Accepts a closure `FnOnce(&TypstWorld) -> R`, runs `comemo` eviction after the closure, and returns `Result<R, TypstAsLibError>`.
  Recommended for scoped low-level access without manual cache management.
- `TypstWorld` and `TypstWorldBuilder` are now public types.
- `comemo` cache eviction is now handled via `Drop` on `TypstWorld` instead of inside `do_compile`.
  This ensures eviction also happens when using `build_world` or `with_world` directly.
- Internal: extracted `TypstWorldBuilder` to centralize world construction.

## [0.14.4] - 2025-10-25

- Update dependencies

## [0.14.4] - 2025-06-13

- More informative typst errors (https://github.com/Relacibo/typst-as-lib/pull/13 by niusia-ua)

## [0.14.3] - 2025-05-06

- Added feature `typst-html`, that allows you to output the document to html. (Also added example for html)

## [0.14.2] - 2025-02-22

- Deprecate `PackageResolverBuilder::builder` function in favour of added `PackageResolver::builder`
- Deprecate `FileSystemResolver::with_local_package_root` function in favour of added `FileSystemResolver::local_package_root` for consistency

## [0.14.1] - 2025-02-22

- Deprecate `PackageResolverBuilder::builder` function in favour of added `PackageResolver::builder`
- Deprecate `FileSystemResolver::with_local_package_root` function in favour of added `FileSystemResolver::local_package_root` for consistency

## [0.14.0] - 2025-02-22

- Added package resolving using `reqwest` (blocking) instead of `ureq`
- Added features `ureq` and `reqwest`. When using feature `packages`, the user has to choose between one of those for use as http library.
- Added function `request_retry_count` in `PackageFileResolverBuilder`, so the user can optionally set the count of maximum request retries (Default is 3).
- Deprecated `PackageResolver::new()` in favour of `PackageResolver::builder()`.
- Renamed function `PackageFileResolverBuilder::set_cache` to `PackageFileResolverBuilder::cache` to be more consistent.

## [0.13.0] - 2025-02-22

- `TypstTemplate` and `TypstTemplateCollection` have been more or less replaced by `TypstEngine`.
- `TypstEngine::builder()` gives you the `TypstEngineBuilder`, where the Engine can be configured.
- `TypstEngineBuilder::build()` then builds the `TypstEngine`.
- `TypstEngine::compile` and `TypstEngine::compile_with_input` remain more or less the same.
- All `*_mut` functions have been scrapped.
- The `TypstTemplateCollection::add_fonts` has been moved/renamed to `TypstEngine::fonts`.
- `TypstEngine::fonts` now accepts `&[u8]` and `Vec<u8>` and reads out the font automatically.
- Sorry for messing with the API so much. Im just never content...

### Migration

- instead of `TypstTemplate[Collection]::new()` use: `TypstEngine::builder()` and after configuration call `TypstEngineBuilder::build()`.
- instead of `TypstTemplate::new(file)` use `TypstEngine::builder().main_file(file). ... .build()`

## [0.12.2] - 2025-02-20

- `FontSearcherOptions` variables are now `pub(crate)`
- Add `typst-kit-embed-fonts` feature to use `typst-kit` feature `embed-fonts`. This causes `typst-kit` use fonts from [typst-assets](https://github.com/typst/typst-assets).

## [0.12.1] - 2025-02-20

- Add getter for fonts variable in `TypstTemplateCollection`, with feature `typst-kit-fonts`.
- Removed unnecessary (each font slot has a OnceLock) Arc<Mutex<\_>> wrapper around fonts with feature `typst-kit-fonts`.
- Removed unnecessary Error `AquireRwLock`
- Added example `font_searcher`

## [0.12.0] - 2025-02-19

- Remove deprecated `TypstTemplate[Collection]::compile_with_input_fast()`.
- Removed fonts argument from `TypstTemplate[Collection]::new()`. Use `TypstTemplate[Collection]::add_fonts()` to add fonts.
- Added optional feature `fonts` that adds capability to use typst-kit for font resolving.
  - Adds function `TypstTemplate[Collection]::search_fonts_with` that accepts `FontSearcherOptions`.
- Updated to typst version 1.13.0
  - Note: Bytes now have to be casted manually: `Bytes::from(array)` now is `Bytes::new(array.to_vec())`
  - Note: `TypstTemplate[Collection]::compile` now returns `impl Document` as output.

## [0.11.1] - 2024-11-11

- Call `comemo::evict(0)` after each call of `typst::compile()`. Can be configured and turned off.
- Deprecate `TypstTemplate[Collection]::compile_with_input_fast()` as it is not really faster.
- Fix: update Cache of library after changing input

## [0.11.0] - 2024-11-11

- `IntoCachedFileResolver` - wraps the file resolver in an in-memory cache
- Add `TypstTemplate[Collection]::compile_with_input_fast()` that takes a mutable reference to `TypstTemplate[Collection]`
- Inject input to sys: input without needing to reinitialize the whole library every time

## [0.10.0] - 2024-10-19

- Updated Typst dependency to version 0.12.0
- compile functions:
  - `tracer` argument removed
  - Return Type of is now wrapped in `Warned` type
- Added optional in-memory-caching of sources and binary files for
  `FileSystemResolver` and `PackageResolver`, that is enabled by default.
- `PackageResolver` has now the cache as generic type argument.
- `PackageResolver` has to be build with the `PackageResolverBuilder`

## [0.9.0] - 2024-10-12

- Fix: Today function - Use Utc::now instead of Local::now
- Support packages, that are installed locally. ([local typst package dir](https://github.com/typst/packages?tab=readme-ov-file#local-packages))

- Breaking: Support caching packages in file system (default: <OS_CACHE_DIR>/typst/packages). Library users now have to specify, if they want to use in memory caching or the file system. Default is file system.

Change

```rust
    let arc = Default::default();
    let template = TypstTemplate::new(vec![font], TEMPLATE_FILE)
        .with_package_file_resolver(arc, None);
```

to

```rust
    let arc = Default::default();
    let template = TypstTemplate::new(vec![font], TEMPLATE_FILE)
        .add_file_resolver(PackageResolver::new(PackageResolverCache::Memory(arc), None));
```

You also can use the filesystem now, which is the default:

```rust
    let template = TypstTemplate::new(vec![font], TEMPLATE_FILE)
        .with_package_file_resolver(None);
```
