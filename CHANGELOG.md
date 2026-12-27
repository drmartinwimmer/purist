# Changelog

## [0.13.1](https://github.com/drmartinwimmer/purist/compare/purist-v0.13.0...purist-v0.13.1) (2026-12-27)


### Bug Fixes

* **prefer_scoped_closures:** permit scoped-closure helper implementations ([c23767a](https://github.com/drmartinwimmer/purist/commit/c23767a4ad8575b3b18fbf9057c4f54079a4fac9))
* **prefer_scoped_closures:** permit scoped-closure helper implementations ([1bab8dd](https://github.com/drmartinwimmer/purist/commit/1bab8dd40eb1b176138dd71cba07361760c0378e)), refs [#100](https://github.com/drmartinwimmer/purist/issues/100)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.13.0 to 0.13.1

## [0.13.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.12.0...purist-v0.13.0) (2026-12-14)


### Features

* **config:** detect ConfigFile attributes, nested config sections, and deserializing loaders ([9f5f30d](https://github.com/drmartinwimmer/purist/commit/9f5f30d850e20eef7df443e6de4485c367b873cc))
* **config:** detect ConfigFile attributes, nested config sections, and deserializing loaders ([eb1c5d2](https://github.com/drmartinwimmer/purist/commit/eb1c5d253643948a37394df1c385fc8261d5d613))
* **config:** support &lt;Subject&gt;Secrets naming and secrets modules ([4fc90d6](https://github.com/drmartinwimmer/purist/commit/4fc90d61f838ce2e3333d139edff586ac2793af8))
* **config:** support &lt;Subject&gt;Secrets naming and secrets modules ([8d75fa2](https://github.com/drmartinwimmer/purist/commit/8d75fa260bf7f2001ff886f43792f14cd923e483))
* **granular-visitor-hooks:** detect destructured Fields loops and manual AST item loops ([4d39e26](https://github.com/drmartinwimmer/purist/commit/4d39e26035d17357528ff209dcde1d5c40fbfda9))
* **granular-visitor-hooks:** detect destructured Fields loops and manual AST item loops ([d9818bb](https://github.com/drmartinwimmer/purist/commit/d9818bb3247604d996b1c218809f90305efde029))
* **prefer-scoped-closures:** detect insert/remove pairs in if-guard conditions ([bc4d17a](https://github.com/drmartinwimmer/purist/commit/bc4d17aad218949482e152ce461241e187b70802))
* **prefer-scoped-closures:** detect insert/remove pairs in if-guard conditions ([0490437](https://github.com/drmartinwimmer/purist/commit/0490437afb94693625398283dbe409cd072c6fea))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.12.0 to 0.13.0

## [0.12.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.11.0...purist-v0.12.0) (2026-11-17)


### ⚠ BREAKING CHANGES

* **diagnostics:** adopt miette::Diagnostic API and unify rule registry
* **diagnostics:** adopt miette::Diagnostic API and unify rule registry

### Features

* **clap:** enforce Cli naming and run(self) encapsulation on Parser structs ([e0e4b01](https://github.com/drmartinwimmer/purist/commit/e0e4b01b588a4a643802554f09d66fca333669df))
* **clap:** enforce Cli naming and run(self) encapsulation on Parser structs ([a1d3742](https://github.com/drmartinwimmer/purist/commit/a1d3742228e8f717bdbf0e7e644ad05e28f77de7))
* **diagnostics:** adopt miette::Diagnostic API and unify rule registry ([7e9527a](https://github.com/drmartinwimmer/purist/commit/7e9527ac9c9c30ad8fff50ef8026bc55cafb76c6))
* **diagnostics:** adopt miette::Diagnostic API and unify rule registry ([f4bee90](https://github.com/drmartinwimmer/purist/commit/f4bee908a23895a271102cf7208b88efc2b831f4))
* **error-types:** enforce &lt;Subject&gt;Error naming and thiserror::Error derive ([9d52844](https://github.com/drmartinwimmer/purist/commit/9d52844c8c96de67fbe7ccf14b160ded43636d85))
* **error-types:** enforce &lt;Subject&gt;Error naming and thiserror::Error derive ([f251e1a](https://github.com/drmartinwimmer/purist/commit/f251e1ad5604249a450b14184a1937ef4499c140))
* **facade:** forbid pub mod command/tools in lib.rs ([0826344](https://github.com/drmartinwimmer/purist/commit/0826344e188470bfc05d1b24d015714176b66877))
* **facade:** forbid pub mod command/tools in lib.rs ([8d96990](https://github.com/drmartinwimmer/purist/commit/8d96990f46561dba09227e01f29aa5f615db931d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.11.0 to 0.12.0

## [0.11.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.10.1...purist-v0.11.0) (2026-10-20)


### Features

* **rules:** support Manifest and Metadata config file and struct names ([09ba311](https://github.com/drmartinwimmer/purist/commit/09ba311cea0ff05290307e8c1f5db24cfd6e28b0))
* **rules:** support Manifest and Metadata config file and struct names ([95e865b](https://github.com/drmartinwimmer/purist/commit/95e865b98a96d468ceab0efd52c004ce261676d2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.10.1 to 0.11.0

## [0.10.1](https://github.com/drmartinwimmer/purist/compare/purist-v0.10.0...purist-v0.10.1) (2026-10-17)


### Bug Fixes

* **config_struct_naming:** avoid flagging tool and behavioral structs as config ([f7f9a3c](https://github.com/drmartinwimmer/purist/commit/f7f9a3c55572d0c553fe27be72fe090018992b11))
* **config_struct_naming:** avoid flagging tool and behavioral structs as config ([2081797](https://github.com/drmartinwimmer/purist/commit/2081797fa6261c642eaca5fe3e636d894fa5867d))
* **no_primitive_flag_clutter:** register missing rules in Cargo.toml config and exempt tool/serde DTOs ([c1837e7](https://github.com/drmartinwimmer/purist/commit/c1837e70f44e6aa5bae0be57d13f7d7aaa83c074))
* **no_primitive_flag_clutter:** register missing rules in Cargo.toml config and exempt tool/serde DTOs ([91aec36](https://github.com/drmartinwimmer/purist/commit/91aec3652ea5002d5baa34576ea4f465056e5c79))
* **no_println_in_libraries:** allow println! in CLI modules and CLI impl helpers ([fb072be](https://github.com/drmartinwimmer/purist/commit/fb072be18fe8d34dfc564bb9eae9bc45316fcf0f))
* **no_println_in_libraries:** allow println! in CLI modules and CLI impl helpers ([7864762](https://github.com/drmartinwimmer/purist/commit/7864762804bd05597425eb402af5bc980a314769))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.10.0 to 0.10.1

## [0.10.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.9.0...purist-v0.10.0) (2026-10-16)


### Features

* **rules:** enforce &lt;Subject&gt;Command, &lt;Subject&gt;Args, and &lt;Subject&gt;Subcommand naming for Clap command structs ([d1349a2](https://github.com/drmartinwimmer/purist/commit/d1349a2b376858787fdfdae64937c29e000b78c2))
* **rules:** enforce &lt;Subject&gt;Config naming for configuration structs while permitting non-config Serde models ([60c4070](https://github.com/drmartinwimmer/purist/commit/60c4070ec742faa99576c8d36aa7340e6c0669d5))
* **rules:** implement purist::command_struct_naming and enforce prefixed Clap command suffixes ([e7f86d9](https://github.com/drmartinwimmer/purist/commit/e7f86d9e40c8660eac6e5c6603ad7f7c0f6727a2))
* **rules:** implement purist::config_struct_naming rule ([6e1db80](https://github.com/drmartinwimmer/purist/commit/6e1db80f46a8fb6c58f808861922cd504377b4c3))


### Bug Fixes

* **free_functions:** permit unit structs for API grouping and namespacing ([192e171](https://github.com/drmartinwimmer/purist/commit/192e171c5834623d7d3c7ac0bbbf447a7e9693de))
* **free_functions:** permit unit structs for API grouping and namespacing ([67ade12](https://github.com/drmartinwimmer/purist/commit/67ade129527a3345584902b95deaaacf48736d64))
* **test_matcher_borrow:** exempt .as_slice() from test_matcher_borrow_simplification ([3265d0d](https://github.com/drmartinwimmer/purist/commit/3265d0d6ad7e11fa2cb1d5dcbe0f61a76a1049b2))
* **test_matcher_borrow:** exempt .as_slice() from test_matcher_borrow_simplification ([5cd6b0c](https://github.com/drmartinwimmer/purist/commit/5cd6b0c9fb7a4caf5138f48b40c0a13f6ed0c21f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.9.0 to 0.10.0

## [0.9.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.8.0...purist-v0.9.0) (2026-10-16)


### Features

* **rules:** implement purist::no_interior_mutability_in_visitors rule ([f5f2732](https://github.com/drmartinwimmer/purist/commit/f5f2732d5eec033cd2a52746ab49704794122357))
* **rules:** implement purist::no_interior_mutability_in_visitors rule ([ff3108d](https://github.com/drmartinwimmer/purist/commit/ff3108d875726a4531e832961a996c20f69475f5))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.8.0 to 0.9.0

## [0.8.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.7.0...purist-v0.8.0) (2026-10-13)


### Features

* **release:** synchronize workspace crates in lockstep via linked-versions ([1abba40](https://github.com/drmartinwimmer/purist/commit/1abba408709962003bfae9f0abdc5286838ac470))
* **release:** synchronize workspace crates in lockstep via linked-versions ([d2c5313](https://github.com/drmartinwimmer/purist/commit/d2c5313bce6cd82ddfba375835d5933a7905b32c))
* **rules:** implement purist::no_primitive_flag_clutter rule ([e30456d](https://github.com/drmartinwimmer/purist/commit/e30456d9bfb310a467dc67961aeab0da440cf4cb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.6.2 to 0.8.0

## [0.7.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.6.1...purist-v0.7.0) (2026-10-12)


### Features

* **no_env_access_outside_config:** allow env access in tools modules ([f527131](https://github.com/drmartinwimmer/purist/commit/f527131dbc0448978f7e0ca7dc5b9d97787b4cef))
* **no_env_access_outside_config:** allow env access in tools modules ([da35bb4](https://github.com/drmartinwimmer/purist/commit/da35bb400c9130ddbc728447c6e68862ed64ecc0))
* **rules:** extend purist::granular_visitor_hooks to catch non-visitor AST iteration ([ed57c71](https://github.com/drmartinwimmer/purist/commit/ed57c71870729204f45310be053c4f9ccc0716a8))
* **rules:** extend purist::granular_visitor_hooks to catch non-visitor AST iteration ([d274749](https://github.com/drmartinwimmer/purist/commit/d2747495fbcf88cf84be35153ef0420982ef8e10))
* **rules:** implement purist::descriptive_checker_names rule ([9edd0e0](https://github.com/drmartinwimmer/purist/commit/9edd0e0c64d30ca785cbeb1b7c730cac340c01c0))
* **rules:** implement purist::descriptive_checker_names rule ([48a19f3](https://github.com/drmartinwimmer/purist/commit/48a19f36829dca962654feb96bb7196ef53f8f4c))
* **rules:** implement purist::granular_visitor_hooks rule ([f76da96](https://github.com/drmartinwimmer/purist/commit/f76da96acde0a1dbd3b42a8d1da171cc623aa709))
* **rules:** implement purist::granular_visitor_hooks rule ([27137d8](https://github.com/drmartinwimmer/purist/commit/27137d8cd548a32c11725367dd3f885b2988b8d1))
* **rules:** implement purist::no_bifurcated_trait_dispatch rule ([aafded2](https://github.com/drmartinwimmer/purist/commit/aafded27916383a90bf95c657ea49d2c10ac643e))
* **rules:** implement purist::no_bifurcated_trait_dispatch rule ([0753225](https://github.com/drmartinwimmer/purist/commit/0753225898c2ef2568b50ad6bf7874977aa64eda))
* **rules:** implement purist::no_has_trait_prefix rule ([b3dbf8b](https://github.com/drmartinwimmer/purist/commit/b3dbf8b3e165eee9f85c4d3ed6b4e6fb1da89587))
* **rules:** implement purist::prefer_scoped_closures rule ([21a8055](https://github.com/drmartinwimmer/purist/commit/21a80559329958f54508d92d2de1347babe828d3))
* **rules:** implement purist::prefer_scoped_closures rule ([67f179d](https://github.com/drmartinwimmer/purist/commit/67f179d2e9c4e40e6548f12d98e6318d34dd0575))


### Bug Fixes

* **ci:** fix workspace package publishing verification and release synchronization ([3c0a376](https://github.com/drmartinwimmer/purist/commit/3c0a376bc6d9129cd33bbd84fb7402d340e568aa))
* **ci:** fix workspace packaging verification and release publishing ([7cc8089](https://github.com/drmartinwimmer/purist/commit/7cc808937fc0eb60d20485126b2ae88734a071ee))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * purist-derive bumped from 0.6.1 to 0.6.2

## [0.6.1](https://github.com/drmartinwimmer/purist/compare/purist-v0.6.0...purist-v0.6.1) (2026-10-10)


### Bug Fixes

* **ci:** publish workspace packages to crates.io ([7d6e332](https://github.com/drmartinwimmer/purist/commit/7d6e3328b9b89d1ed1aee0fd842515041c9cb920))
* **ci:** publish workspace packages to crates.io ([0b7228e](https://github.com/drmartinwimmer/purist/commit/0b7228e5cee8c28608cf2e92adbf3c18ff278939))

## [0.6.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.5.0...purist-v0.6.0) (2026-10-09)


### Features

* **cli:** load Cargo.toml once, default to working directory, and restrict --path to workspace files ([7ae9c35](https://github.com/drmartinwimmer/purist/commit/7ae9c35198881d02ef398024cf91f031b63239b3))
* **cli:** load Cargo.toml once, default to working directory, and restrict --path to workspace files ([b3f26ea](https://github.com/drmartinwimmer/purist/commit/b3f26ea9a8bebd0ed10e38d26daee40ec5101caa))

## [0.5.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.4.0...purist-v0.5.0) (2026-10-08)


### Features

* add --allow flag to disable triggered checks in Cargo.toml ([26931ad](https://github.com/drmartinwimmer/purist/commit/26931ad3f155663222027fe932d34d8a1435e9cc))
* add --allow flag to disable triggered checks in Cargo.toml ([3cf299a](https://github.com/drmartinwimmer/purist/commit/3cf299a6a02217f425852dffcff55fb7301e4ce3))

## [0.4.0](https://github.com/drmartinwimmer/purist/compare/purist-v0.3.0...purist-v0.4.0) (2026-10-07)


### Features

* **check:** reflect purist rename, add markdown/toml/json checks, and use affirmative boolean naming ([11e3dc7](https://github.com/drmartinwimmer/purist/commit/11e3dc7fda10be7a7a339d37a9f928f1fc888a3f))
* **diagnostics:** render console diagnostics with annotate-snippets and anstyle-query ([9af199f](https://github.com/drmartinwimmer/purist/commit/9af199f6b86e88f2b71de979bafa6f19c112d216))
* **diagnostics:** render console diagnostics with annotate-snippets and anstyle-query ([4630e48](https://github.com/drmartinwimmer/purist/commit/4630e48a8e218de1fbbe620bb07f6bf271f4f067))
* **m1:** implement core CLI architecture, multi-crate workspace, and cargo-toml lint configurator ([2480005](https://github.com/drmartinwimmer/purist/commit/248000576ac3a024bf54fcede570597fabfd62c7))
* Milestone 2 — opinionated linter, 23-rule suite, Cargo target discovery, manifest/in-code config, and command ownership refactor ([391c224](https://github.com/drmartinwimmer/purist/commit/391c22425e699286003cdc3ae1b90ba7d2de6062))
* Milestone 3 — linter & formatter runner aggregator (code-review check) ([cf4c469](https://github.com/drmartinwimmer/purist/commit/cf4c469f2b6291440f20562ef3b0eb28906759bf))
* **opinionated:** implement 15 AST rules, Cargo target discovery, and manifest/in-code lint configuration ([1ba5ed8](https://github.com/drmartinwimmer/purist/commit/1ba5ed8acf3266b11e24094b50259587ca7e134d))
* **publish:** configure purist crate and release-please workflow ([932d732](https://github.com/drmartinwimmer/purist/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))
* **publish:** configure purist crate and release-please workflow ([5574a86](https://github.com/drmartinwimmer/purist/commit/5574a86a5e8cd93bae2f6aa46c054aff60d28be2))
* **publish:** configure purist crate and release-please workflow ([b145e7c](https://github.com/drmartinwimmer/purist/commit/b145e7cbd27f16a4599ed6b2cb1d67c5e72f1618))
* **publish:** configure purist crate and release-please workflow ([#17](https://github.com/drmartinwimmer/purist/issues/17)) ([932d732](https://github.com/drmartinwimmer/purist/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))
* **purist:** add googletest_conventions lint rule ([0045346](https://github.com/drmartinwimmer/purist/commit/004534687742a087ff9bcbfe9fc2a0ebc6ef4fa5))
* **purist:** add googletest_conventions lint rule ([69541f1](https://github.com/drmartinwimmer/purist/commit/69541f14a957e7e864fcea2202d3dfbf6bbc2ec6))
* **purist:** add lib_facade_hygiene and no_negative_bool rules, and convert check flags to affirmative ([fc73e66](https://github.com/drmartinwimmer/purist/commit/fc73e6698ff0ff444a72e0bb03a734bb4f2f13b9))
* **purist:** add lib_facade_hygiene rule for concise library root files ([9b35fb7](https://github.com/drmartinwimmer/purist/commit/9b35fb7d6581be1e5528f37d99b4af39a45ebadc))
* **purist:** add max_file_lines rule to enforce file length boundaries ([cbce6cb](https://github.com/drmartinwimmer/purist/commit/cbce6cbc46a8d299267a77565ecfd89e4617958a))
* **purist:** add max_file_lines rule with AST line counting and Cargo.toml configuration ([ce30cd1](https://github.com/drmartinwimmer/purist/commit/ce30cd1e0e1ad101a3ecac4c52bcad471fd0e508))
* **purist:** add max_nesting_depth rule to enforce code readability ([5b1c11e](https://github.com/drmartinwimmer/purist/commit/5b1c11ec0e2db43a5be4762fe96b8b66f9090010))
* **purist:** add max_nesting_depth rule to enforce code readability ([c2e6479](https://github.com/drmartinwimmer/purist/commit/c2e647941e5d30b905050a0a1f9b8f0342133a3e))
* **purist:** add no_double_negation lint rule ([6fcff2b](https://github.com/drmartinwimmer/purist/commit/6fcff2b6aabcf4e40f6c33e56747ceb0cd6918aa))
* **purist:** add no_double_negation lint rule ([b98740b](https://github.com/drmartinwimmer/purist/commit/b98740b0457dabff981b3b85302b77d0b12983b2))
* **purist:** add no_trivial_getters_setters rule to flag redundant accessors (YAGNI) ([e8e427f](https://github.com/drmartinwimmer/purist/commit/e8e427fc76177095c09b9c4f748816d901112cc6))
* **purist:** add no_trivial_getters_setters rule to flag redundant accessors (YAGNI) ([6d510a4](https://github.com/drmartinwimmer/purist/commit/6d510a4964174e4552fc471402c49f8f08a4eaa2))


### Bug Fixes

* **opinionated:** avoid flagging .as_ref() in test_matcher_borrow_simplification ([20931a4](https://github.com/drmartinwimmer/purist/commit/20931a4f2767e5e6c17474ca413a722726e6f89b))
* **opinionated:** avoid flagging .as_ref() in test_matcher_borrow_simplification ([fc03bd0](https://github.com/drmartinwimmer/purist/commit/fc03bd0b0f45cb1142b1ea8dd63b96768bb2c4f0))
* **opinionated:** avoid flagging Path::join calls with relative arguments in path_resolution ([b7f5232](https://github.com/drmartinwimmer/purist/commit/b7f52329824399fe741492a6e255eb4287457453))
* **opinionated:** avoid flagging Path::join calls with relative arguments in path_resolution ([e51c5f4](https://github.com/drmartinwimmer/purist/commit/e51c5f4299c9e35e525e4c2ae1310f58e63bd875))
* **opinionated:** permit println and eprintln in CLI runner methods in no_println_in_libraries ([7d98330](https://github.com/drmartinwimmer/purist/commit/7d9833073229a2070be07469808ca316085212c9))
* **opinionated:** permit println and eprintln in CLI runner methods in no_println_in_libraries ([6df0ffd](https://github.com/drmartinwimmer/purist/commit/6df0ffd9ecf6d7aaec7141cc0213fa6a51f3f94e))
* **opinionated:** permit remove_dir_all in Drop implementations in raii_temp_directories ([c0b7290](https://github.com/drmartinwimmer/purist/commit/c0b729049e5411d9c13ae7619638959c18aa0073))
* **opinionated:** permit remove_dir_all in Drop implementations in raii_temp_directories ([c17084e](https://github.com/drmartinwimmer/purist/commit/c17084e379005c9ca47c94499f0e5edb8cf9c1a1))
* **opinionated:** permit roundtrip conversions in test functions and modules ([b19c50c](https://github.com/drmartinwimmer/purist/commit/b19c50c64385e21dec5b3a24946defac9ea6cb72))
* **opinionated:** permit roundtrip conversions in test functions and test modules ([0a71142](https://github.com/drmartinwimmer/purist/commit/0a71142ba91aa8560a84f51abbab2dd170838566))
* **opinionated:** permit single match when diverging arm uses pattern bindings or guards ([608a188](https://github.com/drmartinwimmer/purist/commit/608a188e5571715fefd844c146969244c34f8ef9))
* **opinionated:** permit single match when diverging arm uses pattern bindings or guards ([d6d9fb2](https://github.com/drmartinwimmer/purist/commit/d6d9fb2268e3c0b169ed47475d52df2afa36d6ca))
* **opinionated:** require 3+ segments and exempt primitive types in use_declarations ([a9e50b9](https://github.com/drmartinwimmer/purist/commit/a9e50b908e2b39ba3957c51266831d54bb3768d4))
* **opinionated:** require 3+ segments and exempt primitive types in use_declarations ([2d388c0](https://github.com/drmartinwimmer/purist/commit/2d388c01124e1fe5b85b0b6ac1b3992ea0e2d317))
* **purist:** adapt rules and AST visitors for syn 3.0 breaking changes ([bbeda1d](https://github.com/drmartinwimmer/purist/commit/bbeda1d0c091c63c1c7661aaec9933bfc1be09c7))
* **release:** synchronize Cargo workspace dependencies and lockfile for release-please ([d9f1009](https://github.com/drmartinwimmer/purist/commit/d9f1009d72a0fc9a31da0da4c2317b5223b763b7))

## [0.3.0](https://github.com/drmartinwimmer/review/compare/purist-v0.2.0...purist-v0.3.0) (2026-10-06)


### Features

* **check:** reflect purist rename, add markdown/toml/json checks, and use affirmative boolean naming ([11e3dc7](https://github.com/drmartinwimmer/review/commit/11e3dc7fda10be7a7a339d37a9f928f1fc888a3f))
* Milestone 3 — linter & formatter runner aggregator (code-review check) ([cf4c469](https://github.com/drmartinwimmer/review/commit/cf4c469f2b6291440f20562ef3b0eb28906759bf))
* **purist:** add googletest_conventions lint rule ([0045346](https://github.com/drmartinwimmer/review/commit/004534687742a087ff9bcbfe9fc2a0ebc6ef4fa5))
* **purist:** add googletest_conventions lint rule ([69541f1](https://github.com/drmartinwimmer/review/commit/69541f14a957e7e864fcea2202d3dfbf6bbc2ec6))
* **purist:** add max_file_lines rule to enforce file length boundaries ([cbce6cb](https://github.com/drmartinwimmer/review/commit/cbce6cbc46a8d299267a77565ecfd89e4617958a))
* **purist:** add max_file_lines rule with AST line counting and Cargo.toml configuration ([ce30cd1](https://github.com/drmartinwimmer/review/commit/ce30cd1e0e1ad101a3ecac4c52bcad471fd0e508))
* **purist:** add no_double_negation lint rule ([6fcff2b](https://github.com/drmartinwimmer/review/commit/6fcff2b6aabcf4e40f6c33e56747ceb0cd6918aa))
* **purist:** add no_double_negation lint rule ([b98740b](https://github.com/drmartinwimmer/review/commit/b98740b0457dabff981b3b85302b77d0b12983b2))
* **purist:** add no_trivial_getters_setters rule to flag redundant accessors (YAGNI) ([e8e427f](https://github.com/drmartinwimmer/review/commit/e8e427fc76177095c09b9c4f748816d901112cc6))
* **purist:** add no_trivial_getters_setters rule to flag redundant accessors (YAGNI) ([6d510a4](https://github.com/drmartinwimmer/review/commit/6d510a4964174e4552fc471402c49f8f08a4eaa2))

## [0.2.0](https://github.com/drmartinwimmer/review/compare/purist-v0.1.0...purist-v0.2.0) (2026-10-04)

### Features

#### CLI & Core Engine

- **cli:** introduce standalone `purist` CLI with support for recursive directory scanning, path filtering, and `--format json|text` output modes ([932d732](https://github.com/drmartinwimmer/review/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))
- **diagnostics:** render rich terminal error/warning diagnostics with annotated source code snippets, line/column pointers, severity highlights, and actionable suggestions via `annotate-snippets` and ANSI styling ([932d732](https://github.com/drmartinwimmer/review/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))
- **configuration:** support granular rule level configuration (`allow`, `warn`, `deny`) via configuration files and inline file-level comment suppressions (`// purist: allow(<rule>)`) ([932d732](https://github.com/drmartinwimmer/review/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))
- **release:** configure Release Please automated release and publishing workflow for `purist` ([#17](https://github.com/drmartinwimmer/review/issues/17)) ([932d732](https://github.com/drmartinwimmer/review/commit/932d732a32ae6ea94f9a4379de6d9d5dcb52418e))

#### Encapsulation & Architectural Boundaries

- **clap_struct_encapsulation:** require CLI command structs to keep fields private and expose a `run(self)` execution method
- **cli_run_consumes_self:** require CLI `run(self)` methods to take `self` by value rather than by reference to eliminate redundant cloning
- **centralized_command_execution:** flag uncentralized process invocations (`std::process::Command`), requiring centralized runner abstractions
- **no_inline_mods:** require submodules to reside in dedicated files rather than inline module blocks in root files
- **free_functions:** forbid dummy empty namespace structs used solely to group static methods in favor of free functions

#### Code Hygiene & Readability

- **use_declarations_over_qualified_paths:** flag verbose, deeply nested inline paths in signatures and expressions in favor of module-level `use` declarations
- **no_wildcard_imports:** disallow wildcard `use path::*` imports outside test scopes and preludes to prevent namespace pollution and name collisions
- **no_redundant_wrappers:** detect and flag trivial wrapper functions that merely forward arguments without additional logic or transformations
- **no_println_in_libraries:** prohibit raw `println!` and `eprintln!` calls in library crates, requiring structured returns or diagnostics
- **clippy_suppress:** enforce hygienic lint suppressions by requiring an explicit `reason` attribute on all `#[allow(...)]` and `#[expect(...)]` directives

#### Idiomatic Rust Patterns

- **single_match_to_let_else:** suggest replacing single-variant `match` expressions with diverging early exits using idiomatic `let ... else` statements
- **idiomatic_option_bool_mapping:** suggest replacing verbose `if let Some(...) = opt { expr } else { false }` with expressive `Option::is_some_and` or combinators
- **no_redundant_conversions:** flag redundant sequential serialization and deserialization roundtrips (e.g. converting between JSON values and strings repeatedly)

#### Robustness & Error Handling

- **error_types:** disallow unstructured error types (`Result<T, String>` or `Result<T, &'static str>`) in favor of structured `thiserror` enums or `anyhow::Result`
- **no_boxed_dyn_error:** prohibit `Box<dyn Error>` in public and production function signatures
- **exit_code_hygiene:** disallow direct `std::process::exit` calls in library modules to preserve proper RAII unwinding and cleanup
- **path_resolution:** disallow unanchored relative path literals in production filesystem operations to prevent runtime working-directory sensitivity
- **no_env_access_outside_config:** restrict direct `std::env` reads to dedicated configuration modules

#### Testing Hygiene

- **test_patterns:** enforce descriptive three-part test names (`<verb>_<scenario>_<outcome>`), GoogleTest matchers, and error propagation (`?`) over panicking `.unwrap()`
- **no_test_prefix:** forbid redundant `test_` prefixes in test function names
- **no_unsafe_in_tests:** prohibit unsuppressed `unsafe` blocks in test functions
- **raii_temp_directories:** require RAII temporary directory guards over manual `fs::remove_dir_all` calls in test suites
- **test_matcher_borrow_simplification:** flag unnecessary `.as_str()` and `.as_slice()` conversion calls inside GoogleTest assertion matchers
