---
title: Licences
about: The licence of the bench, of ELK, and of every package built into it.
---

# Licences

This topic is written by `tools/licences.mjs` from the lock files. Do not edit it by hand.

Gulliver Bench is licensed under the **Apache License, Version 2.0**. Its text is below.

## ELK

The **Eclipse Layout Kernel**, in its port to Rust, places every picture the bench draws. It is built in as it is
published, unchanged: the package `elk-layout` and the `org-eclipse-elk-*` packages it brings in. ELK is
licensed under the **Eclipse Public License, Version 2.0**, and that is the licence the bench takes it under. Its
source code is available under that licence from <https://crates.io/crates/elk-layout> and from
<https://github.com/openedges/elk-rs>. The licence's text is below.

## What the program is built from

Every package the program's lock file names, with the licences each is offered under. Where there is a choice,
the bench takes the one that asks least: for most, that its notice is kept; for ELK, the Eclipse Public License.

**0BSD or Apache-2.0 or MIT**

adler2 2.0.1

**Apache-2.0**

gulliver 0.17.3, rmcp 3.12.1, rmcp-macros 3.12.1, sync_wrapper 1.0.3, tao 0.38.0, unicode-general-category 1.1.0

**Apache-2.0 WITH LLVM-exception**

ar_archive_writer 0.5.5, target-lexicon 0.13.5

**Apache-2.0 or Apache-2.0 WITH LLVM-exception or MIT**

linux-raw-sys 0.12.1, rustix 1.1.6, wasi 0.11.1+wasi-snapshot-preview1, wasip2 1.0.4+wasi-0.2.12, wit-bindgen 0.57.1

**Apache-2.0 or BSD-2-Clause or MIT**

zerocopy 0.8.66

**Apache-2.0 or BSD-3-Clause or MIT**

encoding_rs 0.8.44, num_enum 0.7.6, num_enum_derive 0.7.6

**Apache-2.0 or BSL-1.0**

ryu-js 1.0.4

**Apache-2.0 or CC0-1.0 or MIT-0**

dunce 1.0.5

**Apache-2.0 or LGPL-2.1-or-later or MIT**

r-efi 5.3.0, r-efi 6.0.0

**Apache-2.0 or MIT**

annotate-snippets 0.12.18, anstream 1.0.1, anstyle 1.0.15, anstyle-parse 1.0.1, anstyle-query 1.1.6, anstyle-wincon 3.0.12, anyhow 1.0.105, arraydeque 0.5.1, async-broadcast 0.7.2, async-channel 2.5.0, async-executor 1.14.1, async-io 2.6.0, async-lock 3.5.0, async-process 2.6.0, async-recursion 1.2.0, async-signal 0.2.15, async-task 4.8.0, async-trait 0.1.92, atomic-waker 1.1.2, autocfg 1.5.1, base64 0.21.7, base64 0.23.1, bit-set 0.11.1, bit-vec 0.10.2, bitflags 2.13.2, block-buffer 0.12.1, blocking 1.7.0, bstr 1.14.0, bumpalo 3.20.4, camino 1.2.6, cargo-platform 0.3.3, cargo_toml 1.0.1, cc 1.13.0, cesu8 1.1.0, cfg-expr 0.20.11, cfg-if 1.0.5, chrono 0.4.45, clap 4.6.10, clap_builder 4.6.10, clap_derive 4.6.9, clap_lex 1.1.2, colorchoice 1.0.6, concurrent-queue 2.5.0, const-oid 0.10.3, cookie 0.18.3, core-foundation 0.10.1, core-foundation-sys 0.8.7, core-graphics 0.25.0, core-graphics-types 0.2.0, core_detect 1.0.0, cpufeatures 0.3.1, crc32fast 1.5.6, crossbeam-channel 0.5.17, crossbeam-utils 0.8.23, crypto-common 0.2.2, ctor 1.0.14, dbus 0.9.12, deranged 0.5.9, digest 0.11.3, dirs 7.0.0, dirs-sys 0.5.0, displaydoc 0.2.7, dpi 0.1.2, dtoa 1.0.11, dyn-clone 1.0.20, embed_plist 1.2.2, encoding_rs_io 0.1.8, enumflags2 0.7.12, enumflags2_derive 0.7.12, equivalent 1.0.3, erased-serde 0.4.11, errno 0.3.15, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 2.5.0, fdeflate 0.3.7, field-offset 0.3.6, find-msvc-tools 0.1.17, flate2 1.1.11, fnv 1.0.7, foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, form_urlencoded 1.2.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-lite 2.7.0, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getopts 0.2.24, getrandom 0.3.4, getrandom 0.4.3, glob 0.3.4, granit-parser 1.3.0, hashbrown 0.12.3, hashbrown 0.14.5, hashbrown 0.17.2, heck 0.5.0, hermit-abi 0.5.3, hex 0.4.3, home 0.5.12, html5ever 0.40.1, http 1.6.0, httparse 1.10.1, httpdate 1.0.3, hybrid-array 0.4.15, ident_case 1.0.1, idna 1.1.0, idna_adapter 1.2.2, indexmap 1.9.3, indexmap 2.14.2, ipnet 2.12.3, is_terminal_polyfill 1.70.2, itoa 1.0.19, jni 0.21.1, jni-sys 0.3.1, jni-sys 0.4.1, jni-sys-macros 0.4.1, js-sys 0.3.107, json-event-parser 0.2.3, json-patch 5.0.0, jsonptr 0.8.2, keyboard-types 0.8.3, libc 0.2.191, libdbus-sys 0.2.7, link-section 0.19.4, lock_api 0.4.14, log 0.4.35, markup5ever 0.40.0, md-5 0.11.0, mime 0.3.18, muda 0.22.2, multiversion_no_op 1.0.0, ndk 0.9.0, ndk-context 0.1.1, ndk-sys 0.6.0+11769913, nohash-hasher 0.2.0, normpath 1.5.2, num-conv 0.2.2, num-traits 0.2.19, object 0.39.1, once_cell 1.21.4, once_cell_polyfill 1.70.2, opener 0.8.5, ordered-stream 0.2.0, oxigraph 0.5.13, oxiri 0.2.11, oxjsonld 0.2.7, oxrdf 0.3.5, oxrdfio 0.2.7, oxrdfxml 0.2.5, oxsdatatypes 0.2.4, oxttl 0.2.5, parking 2.2.1, parking_lot 0.12.5, parking_lot_core 0.9.12, pastey 0.2.3, percent-encoding 2.3.2, pest 2.9.7, pest_derive 2.9.7, pest_generator 2.9.7, pest_meta 2.9.7, pest_stack_guard 1.0.1, pin-project-lite 0.2.19, piper 0.2.5, pkg-config 0.3.34, png 0.18.1, polling 3.12.0, portable-atomic 1.15.0, portable-atomic-util 0.2.8, powerfmt 0.2.1, ppv-lite86 0.2.21, proc-macro-crate 3.5.0, proc-macro2 1.0.107, psm 0.1.32, quote 1.0.47, rand 0.9.5, rand_chacha 0.9.0, rand_core 0.9.5, ref-cast 1.0.27, ref-cast-impl 1.0.27, regex 1.13.2, regex-automata 0.4.19, regex-syntax 0.8.12, reqwest 0.13.5, rustc-hash 2.1.4, rustc_version 0.4.1, rustversion 1.0.23, scopeguard 1.2.0, semver 1.0.28, serde 1.0.230, serde-saphyr 1.3.0, serde-untagged 0.1.9, serde_core 1.0.230, serde_derive 1.0.230, serde_derive_internals 0.29.1, serde_derive_internals 0.30.0, serde_json 1.0.157, serde_path_to_error 0.1.20, serde_repr 0.1.21, serde_spanned 1.1.3, serde_with 3.25.0, serde_with_macros 3.25.0, serialize-to-javascript 0.1.2, serialize-to-javascript-impl 0.1.2, servo_arc 0.5.0, sha1 0.11.0, sha2 0.11.3, shlex 2.0.1, signal-hook-registry 1.4.9, simdutf8 0.1.5, siphasher 1.0.4, smallvec 1.16.6, socket2 0.6.5, softbuffer 0.4.8, sparesults 0.3.5, spareval 0.2.9, spargebra 0.4.8, sparopt 0.3.9, stable_deref_trait 1.2.1, stacker 0.1.25, string_cache 0.11.0, string_cache_codegen 0.11.2, svg 0.18.0, swift-rs 1.0.9, syn 2.0.119, syn 3.0.10, system-deps 7.0.8, system-deps 9.0.1, tao-macros 0.1.4, tauri 2.13.0, tauri-build 2.8.0, tauri-codegen 2.8.0, tauri-macros 2.8.0, tauri-plugin 2.8.0, tauri-plugin-dialog 2.9.0, tauri-plugin-fs 2.8.0, tauri-runtime 2.13.0, tauri-runtime-wry 2.13.0, tauri-utils 2.11.0, tempfile 3.27.0, tendril 0.5.1, thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, time 0.3.55, time-core 0.1.9, time-macros 0.2.32, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.21+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spec-1.1.0, typeid 1.0.3, typenum 1.20.1, ucd-trie 0.1.8, unicase 2.10.0, unicode-segmentation 1.13.3, unicode-width 0.2.3, url 2.5.9, utf8_iter 1.1.0, utf8parse 0.2.2, utf_types 1.0.0, uuid 1.29.3, version_check 0.9.5, wait-timeout 0.2.1, wasm-bindgen 0.2.130, wasm-bindgen-futures 0.4.80, wasm-bindgen-macro 0.2.130, wasm-bindgen-macro-support 0.2.130, wasm-bindgen-shared 0.2.130, wasm-streams 0.5.0, web-sys 0.3.107, web-time 1.1.0, web_atoms 0.3.0, winapi 0.3.9, winapi-i686-pc-windows-gnu 0.4.0, winapi-x86_64-pc-windows-gnu 0.4.0, window-vibrancy 0.8.1, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.3.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.101.0, windows-sys 0.45.0, windows-sys 0.61.2, windows-targets 0.42.2, windows-threading 0.2.1, windows-version 0.1.7, windows_aarch64_gnullvm 0.42.2, windows_aarch64_msvc 0.42.2, windows_i686_gnu 0.42.2, windows_i686_msvc 0.42.2, windows_x86_64_gnu 0.42.2, windows_x86_64_gnullvm 0.42.2, windows_x86_64_msvc 0.42.2, wry 0.58.2

**Apache-2.0 or MIT or Unicode-3.0**

unicode-ident 1.0.27, unicode-normalization 0.1.26

**Apache-2.0 or MIT or Zlib**

bytemuck 1.25.2, dispatch2 0.3.1, miniz_oxide 0.8.9, miniz_oxide 0.9.1, objc2-app-kit 0.3.2, objc2-cloud-kit 0.3.2, objc2-core-data 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-image 0.3.2, objc2-core-location 0.3.2, objc2-core-text 0.3.2, objc2-exception-helper 0.1.1, objc2-quartz-core 0.3.2, objc2-ui-kit 0.3.2, objc2-uniform-type-identifiers 0.3.2, objc2-user-notifications 0.3.2, objc2-web-kit 0.3.2, raw-window-handle 0.6.2, static_vcruntime 3.0.0, tinyvec 1.13.3

**BSD-3-Clause**

alloc-no-stdlib 3.0.0, alloc-stdlib 0.3.0

**BSD-3-Clause or MIT**

brotli 9.1.5, brotli-decompressor 6.4.2, matchit 0.8.4

**BSL-1.0**

clipboard-win 5.5.0, error-code 3.4.0

**EPL-2.0 or GPL-3.0-or-later**

elk-layout 0.12.5, org-eclipse-elk-alg-common 0.12.5, org-eclipse-elk-alg-disco 0.12.5, org-eclipse-elk-alg-force 0.12.5, org-eclipse-elk-alg-graphviz-dot 0.12.5, org-eclipse-elk-alg-graphviz-layouter 0.12.5, org-eclipse-elk-alg-layered 0.12.5, org-eclipse-elk-alg-libavoid 0.12.5, org-eclipse-elk-alg-mrtree 0.12.5, org-eclipse-elk-alg-radial 0.12.5, org-eclipse-elk-alg-rectpacking 0.12.5, org-eclipse-elk-alg-spore 0.12.5, org-eclipse-elk-alg-topdownpacking 0.12.5, org-eclipse-elk-alg-vertiflex 0.12.5, org-eclipse-elk-conn-gmf 0.12.5, org-eclipse-elk-core 0.12.5, org-eclipse-elk-graph 0.12.5, org-eclipse-elk-graph-json 0.12.5

**ISC**

json5 0.4.1

**MIT**

atk 0.19.0, atk-sys 0.19.0, axum 0.8.9, axum-core 0.5.6, block2 0.6.2, bytes 1.12.2, cairo-rs 0.22.11, cairo-sys-rs 0.22.9, cargo_metadata 0.23.1, cfb 0.14.0, cfg_aliases 0.2.2, combine 4.6.9, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, dashmap 6.2.1, derive_more 2.1.1, derive_more-impl 2.1.1, dlopen2 0.8.2, dlopen2_derive 0.4.3, dom_query 0.30.0, embed-resource 3.0.12, endi 1.1.1, endian-type 0.2.0, gdk 0.19.0, gdk-pixbuf 0.22.11, gdk-pixbuf-sys 0.22.9, gdk-sys 0.19.0, gdkwayland-sys 0.19.0, gdkx11 0.19.0, gdkx11-sys 0.19.0, gio 0.22.11, gio-sys 0.22.11, glib 0.22.11, glib-macros 0.22.11, glib-sys 0.22.11, gobject-sys 0.22.9, gtk 0.19.0, gtk-sys 0.19.0, gtk3-macros 0.19.0, http-body 1.1.0, http-body-util 0.1.5, hyper 1.13.0, hyper-util 0.1.21, ico 0.6.0, infer 0.22.0, javascriptcore-rs 2.1.0, javascriptcore-rs-sys 2.1.0, libredox 0.1.25, memoffset 0.9.1, mio 1.2.5, new_debug_unreachable 1.0.6, nibble_vec 0.1.0, nix 0.31.4, objc2 0.6.5, objc2-encode 4.1.0, objc2-foundation 0.3.2, oxilangtag 0.1.6, pango 0.22.9, pango-sys 0.22.11, peg 0.8.6, peg-macros 0.8.6, peg-runtime 0.8.6, phf 0.14.0, phf_codegen 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0, plist 1.10.5, precomputed-hash 0.1.1, pulldown-cmark 0.13.6, pulldown-cmark-escape 0.11.0, quick-xml 0.37.5, quick-xml 0.42.0, radix_trie 0.3.1, redox_syscall 0.5.18, redox_users 0.5.3, rfd 0.18.0, rustyline 19.0.0, schemars 0.8.22, schemars 1.2.3, schemars_derive 0.8.22, schemars_derive 1.2.3, simd-adler32 0.3.10, slab 0.4.12, soup3 0.9.0, soup3-sys 0.9.0, strsim 0.11.1, strum 0.28.0, strum_macros 0.28.0, synstructure 0.14.0, tauri-winres 0.3.7, tokio 1.54.1, tokio-macros 2.7.2, tokio-util 0.7.20, tower 0.5.3, tower-http 0.6.11, tower-http 0.7.1, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36, try-lock 0.2.5, ts-rs 12.0.1, ts-rs-macros 12.0.1, uds_windows 1.2.1, urlpattern 0.6.0, version-compare 0.2.1, vswhom 0.1.0, vswhom-sys 0.1.3, want 0.3.2, webkit2gtk 3.1.0, webkit2gtk-sys 3.1.0, webview2-com 0.39.1, webview2-com-macros 0.8.1, webview2-com-sys 0.39.1, which 8.0.7, winnow 1.0.5, winreg 0.56.0, x11 2.21.0, x11-dl 2.21.0, zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zcheapstr 1.4.0, zmij 1.0.23, zvariant 5.15.1, zvariant_derive 5.15.1, zvariant_utils 4.2.0

**MIT or Unlicense**

aho-corasick 1.1.5, byteorder 1.5.1, jiff 1.1.0, jiff-core 1.1.0, jiff-tzdb 1.0.0, jiff-tzdb-platform 1.0.0, memchr 2.8.4, same-file 1.0.6, termcolor 1.4.1, walkdir 2.5.1, winapi-util 0.1.11

**MPL-2.0**

cssparser 0.38.0, cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0, selectors 0.41.0

**Unicode-3.0**

icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7

**Zlib**

foldhash 0.2.0

## What the page is built from

**MIT**

react 19.3.1, react-dom 19.3.1, scheduler 0.28.0

## Apache License, Version 2.0

```text

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

## Eclipse Public License, Version 2.0

```text
Eclipse Public License - v 2.0

THE ACCOMPANYING PROGRAM IS PROVIDED UNDER THE TERMS OF THIS ECLIPSE
PUBLIC LICENSE ("AGREEMENT"). ANY USE, REPRODUCTION OR DISTRIBUTION OF
THE PROGRAM CONSTITUTES RECIPIENT'S ACCEPTANCE OF THIS AGREEMENT.

1. DEFINITIONS

"Contribution" means:

  a) in the case of the initial Contributor, the initial content
     Distributed under this Agreement, and
  b) in the case of each subsequent Contributor:
     i)  changes to the Program, and
     ii) additions to the Program;

     where such changes and/or additions to the Program originate from
     and are Distributed by that particular Contributor. A Contribution
     "originates" from a Contributor if it was added to the Program by
     such Contributor itself or anyone acting on such Contributor's
     behalf. Contributions do not include changes or additions to the
     Program that are not Modified Works.

"Contributor" means any person or entity that Distributes the Program.

"Licensed Patents" mean patent claims licensable by a Contributor which
are necessarily infringed by the use or sale of its Contribution alone
or when combined with the Program.

"Program" means the Contributions Distributed in accordance with this
Agreement.

"Recipient" means anyone who receives the Program under this Agreement
or any Secondary License (as applicable), including Contributors.

"Derivative Works" shall mean any work, whether in Source Code or other
form, that is based on (or derived from) the Program and for which the
editorial revisions, annotations, elaborations, or other modifications
represent, as a whole, an original work of authorship.

"Modified Works" shall mean any work in Source Code or other form that
results from an addition to, deletion from, or modification of the
contents of the Program, including, for purposes of clarity any new file
in Source Code form that contains any contents of the Program. Modified
Works shall not include works that contain only declarations,
interfaces, types, classes, structures, or files of the Program solely
in each case in order to link to, bind by name, or subclass the Program
or Modified Works thereof.

"Distribute" means the acts of a) distributing or b) making available in
any manner that enables the transfer of a copy.

"Source Code" means the form of a Program preferred for making
modifications, including but not limited to software source code,
documentation source, and configuration files.

"Secondary License" means either the GNU General Public License, Version
2.0, or any later versions of that license, including any exceptions or
additional permissions as identified by the initial Contributor.

2. GRANT OF RIGHTS

  a) Subject to the terms of this Agreement, each Contributor hereby
     grants Recipient a non-exclusive, worldwide, royalty-free copyright
     license to reproduce, prepare Derivative Works of, publicly display,
     publicly perform, Distribute and sublicense the Contribution of such
     Contributor, if any, and such Derivative Works.
  b) Subject to the terms of this Agreement, each Contributor hereby
     grants Recipient a non-exclusive, worldwide, royalty-free patent license
     under Licensed Patents to make, use, sell, offer to sell, import and
     otherwise transfer the Contribution of such Contributor, if any, in
     Source Code or other form. This patent license shall apply to the
     combination of the Contribution and the Program if, at the time the
     Contribution is added by the Contributor, such addition of the
     Contribution causes such combination to be covered by the
     Licensed Patents. The patent license shall not apply to any other
     combinations which include the Contribution. No hardware per se is
     licensed hereunder.
  c) Recipient understands that although each Contributor grants the
     licenses to its Contributions set forth herein, no assurances are
     provided by any Contributor that the Program does not infringe the
     patent or other intellectual property rights of any other entity. Each
     Contributor disclaims any liability to Recipient for claims brought by
     any other entity based on infringement of intellectual property rights
     or otherwise. As a condition to exercising the rights and licenses
     granted hereunder, each Recipient hereby assumes sole responsibility to
     secure any other intellectual property rights needed, if any. For
     example, if a third party patent license is required to allow Recipient
     to Distribute the Program, it is Recipient's responsibility to acquire
     that license before distributing the Program.
  d) Each Contributor represents that to its knowledge it has sufficient
     copyright rights in its Contribution, if any, to grant the copyright
     license set forth in this Agreement.
  e) Notwithstanding the terms of any Secondary License, no Contributor
     makes additional grants to any Recipient (other than those set forth in
     this Agreement) as a result of such Recipient's receipt of the Program
     under the terms of a Secondary License (if permitted under the terms of
     Section 3).

3. REQUIREMENTS

3.1 If a Contributor Distributes the Program in any form, then:

  a) the Program must also be made available as Source Code, in accordance
     with section 3.2, and the Contributor must accompany the Program with a
     statement that the Source Code for the Program is available under this
     Agreement, and informs Recipients how to obtain it in a reasonable
     manner on or through a medium customarily used for software exchange;
     and
  b) the Contributor may Distribute the Program under a license different
     than this Agreement, provided that such license:
     i)   effectively disclaims on behalf of all other Contributors all
          warranties and conditions, express and implied, including warranties or
          conditions of title and non-infringement, and implied warranties or
          conditions of merchantability and fitness for a particular purpose;
     ii)  effectively excludes on behalf of all other Contributors all
          liability for damages, including direct, indirect, special, incidental
          and consequential damages, such as lost profits;
     iii) does not attempt to limit or alter the recipients' rights in the
          Source Code under section 3.2; and
     iv)  requires any subsequent distribution of the Program by any party to
          be under a license that satisfies the requirements of this section 3.

3.2 When the Program is Distributed as Source Code:

  a) it must be made available under this Agreement, or if the Program (i)
     is combined with other material in a separate file or files made
     available under a Secondary License, and (ii) the initial Contributor
     attached to the Source Code the notice described in Exhibit A of this
     Agreement, then the Program may be made available under the terms of
     such Secondary Licenses, and
  b) a copy of this Agreement must be included with each copy of
     the Program.

3.3 Contributors may not remove or alter any copyright, patent,
trademark, attribution notices, disclaimers of warranty, or limitations
of liability ('notices') contained within the Program from any copy of
the Program which they Distribute, provided that Contributors may add
their own appropriate notices.

4. COMMERCIAL DISTRIBUTION

Commercial distributors of software may accept certain responsibilities
with respect to end users, business partners and the like. While this
license is intended to facilitate the commercial use of the Program, the
Contributor who includes the Program in a commercial product offering
should do so in a manner which does not create potential liability for
other Contributors. Therefore, if a Contributor includes the Program in
a commercial product offering, such Contributor ("Commercial
Contributor") hereby agrees to defend and indemnify every other
Contributor ("Indemnified Contributor") against any losses, damages and
costs (collectively "Losses") arising from claims, lawsuits and other
legal actions brought by a third party against the Indemnified
Contributor to the extent caused by the acts or omissions of such
Commercial Contributor in connection with its distribution of the
Program in a commercial product offering. The obligations in this
section do not apply to any claims or Losses relating to any actual or
alleged intellectual property infringement. In order to qualify, an
Indemnified Contributor must: a) promptly notify the Commercial
Contributor in writing of such claim, and b) allow the Commercial
Contributor to control, and cooperate with the Commercial Contributor
in, the defense and any related settlement negotiations. The Indemnified
Contributor may participate in any such claim at its own expense.

For example, a Contributor might include the Program in a commercial
product offering, Product X. That Contributor is then a Commercial
Contributor. If that Commercial Contributor then makes performance
claims, or offers warranties related to Product X, those performance
claims and warranties are such Commercial Contributor's responsibility
alone. Under this section, the Commercial Contributor would have to
defend claims against the other Contributors related to those
performance claims and warranties, and if a court requires any other
Contributor to pay any damages as a result, the Commercial Contributor
must pay those damages.

5. NO WARRANTY

EXCEPT AS EXPRESSLY SET FORTH IN THIS AGREEMENT, AND TO THE EXTENT
PERMITTED BY APPLICABLE LAW, THE PROGRAM IS PROVIDED ON AN "AS IS"
BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR
IMPLIED INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF
TITLE, NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR
PURPOSE. Each Recipient is solely responsible for determining the
appropriateness of using and distributing the Program and assumes all
risks associated with its exercise of rights under this Agreement,
including but not limited to the risks and costs of program errors,
compliance with applicable laws, damage to or loss of data, programs or
equipment, and unavailability or interruption of operations.

6. DISCLAIMER OF LIABILITY

EXCEPT AS EXPRESSLY SET FORTH IN THIS AGREEMENT, AND TO THE EXTENT
PERMITTED BY APPLICABLE LAW, NEITHER RECIPIENT NOR ANY CONTRIBUTORS
SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING WITHOUT LIMITATION LOST
PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OR DISTRIBUTION OF THE PROGRAM OR THE
EXERCISE OF ANY RIGHTS GRANTED HEREUNDER, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGES.

7. GENERAL

If any provision of this Agreement is invalid or unenforceable under
applicable law, it shall not affect the validity or enforceability of
the remainder of the terms of this Agreement, and without further action
by the parties hereto, such provision shall be reformed to the minimum
extent necessary to make such provision valid and enforceable.

If Recipient institutes patent litigation against any entity (including
a cross-claim or counterclaim in a lawsuit) alleging that the Program
itself (excluding combinations of the Program with other software or
hardware) infringes such Recipient's patent(s), then such Recipient's
rights granted under Section 2(b) shall terminate as of the date such
litigation is filed.

All Recipient's rights under this Agreement shall terminate if it fails
to comply with any of the material terms or conditions of this Agreement
and does not cure such failure in a reasonable period of time after
becoming aware of such noncompliance. If all Recipient's rights under
this Agreement terminate, Recipient agrees to cease use and distribution
of the Program as soon as reasonably practicable. However, Recipient's
obligations under this Agreement and any licenses granted by Recipient
relating to the Program shall continue and survive.

Everyone is permitted to copy and distribute copies of this Agreement,
but in order to avoid inconsistency the Agreement is copyrighted and may
only be modified in the following manner. The Agreement Steward reserves
the right to publish new versions (including revisions) of this
Agreement from time to time. No one other than the Agreement Steward has
the right to modify this Agreement. The Eclipse Foundation is the
initial Agreement Steward. The Eclipse Foundation may assign the
responsibility to serve as the Agreement Steward to a suitable separate
entity. Each new version of the Agreement will be given a distinguishing
version number. The Program (including Contributions) may always be
Distributed subject to the version of the Agreement under which it was
received. In addition, after a new version of the Agreement is
published, Contributor may elect to Distribute the Program (including
its Contributions) under the new version.

Except as expressly stated in Sections 2(a) and 2(b) above, Recipient
receives no rights or licenses to the intellectual property of any
Contributor under this Agreement, whether expressly, by implication,
estoppel or otherwise. All rights in the Program not expressly granted
under this Agreement are reserved. Nothing in this Agreement is intended
to be enforceable by any entity that is not a Contributor or Recipient.
No third-party beneficiary rights are created under this Agreement.

Exhibit A - Form of Secondary Licenses Notice

"This Source Code may also be made available under the following
Secondary Licenses when the conditions for such availability set forth
in the Eclipse Public License, v. 2.0 are satisfied: GNU General Public License v3.0 or later."

  Simply including a copy of this Agreement, including this Exhibit A is
  not sufficient to license the Source Code under Secondary Licenses.

  If it is not possible or desirable to put the notice in a particular
  file, then You may include the notice in a location (such as a LICENSE
  file in a relevant directory) where a recipient would be likely to
  look for such a notice.

  You may add additional accurate notices of copyright ownership.


Applicable Project Notices
==========================

Notices for Eclipse Layout Kernel

This content is produced and maintained by the Eclipse Layout Kernel project.

  Project home: https://projects.eclipse.org/projects/modeling.elk

Trademarks

Eclipse Layout Kernel is a trademark of the Eclipse Foundation.

Copyright

All content is the property of the respective authors or their employers. For
more information regarding authorship of content, please consult the listed
source code repository logs.

Declared Project Licenses

This program and the accompanying materials are made available under the
terms of the Eclipse Public License 2.0 which is available at
http://www.eclipse.org/legal/epl-2.0.

This Source Code may also be made available under the following Secondary
Licenses when the conditions for such availability set forth in the Eclipse
Public License v. 2.0 are satisfied: GPL-3.0 which is available at
https://www.gnu.org/licenses/gpl-3.0-standalone.html.

SPDX-License-Identifier: EPL-2.0 OR GPL-3.0-or-later

Source Code

The project maintains the following source code repositories:

  https://github.com/eclipse-elk/elk
  https://github.com/eclipse-elk/elk-models

Third-party Content

This project leverages the following third party content.

Dependencies automatically captured by the license-check-plugin: see DEPENDENCIES

The following third-party content and licences are either not automatically
captured or are used in the elk-models repository
(https://github.com/eclipse-elk/elk-models).

libavoid (0.3.1)

  License: GNU Lesser General Public License, 2.1

Ptolemy demo models (n/a)

  License: Ptolemy License (Custom)

Cryptography

Content may contain encryption software. The country in which you are currently
may have restrictions on the import, possession, and use, and/or re-export to
another country, of encryption software. BEFORE using any encryption software,
please check the country's laws, regulations and policies concerning the import,
possession, or use, and re-export of encryption software, to see if this is
permitted.
```
