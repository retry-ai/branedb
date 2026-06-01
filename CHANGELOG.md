# Changelog

## [0.5.0](https://github.com/branedb/branedb/compare/branedb-v0.4.1...branedb-v0.5.0) (2026-06-01)


### Features

* add BraneDB memory MCP server prototype ([103f12a](https://github.com/branedb/branedb/commit/103f12af823937a874378a495e9f74331dd58a6f))
* add local semantic recall to memory MCP server ([741863e](https://github.com/branedb/branedb/commit/741863e720204547d64529d57eb98356813840b5))
* add memory reports: delta (session) and community (topic) generation ([7cce50c](https://github.com/branedb/branedb/commit/7cce50c7a9f65bd0d762153cf6604abe7d29438c))
* auto-consolidate memory reports at checkpoint ([281d112](https://github.com/branedb/branedb/commit/281d1127e2604ce549c38fbd35b8f79c2bd19304))
* surface reports in recall and the visualizer (surface-first memory) ([3785e0a](https://github.com/branedb/branedb/commit/3785e0abaefe1c3030830b4b01f8b8bea5c0429f))
* implement semantic search with HNSW indexing ([0d64fbc](https://github.com/branedb/branedb/commit/0d64fbccc6f86292fa2fd99634b8d4b5921491fa))
* add REST API and visualizer UI for semantic search ([7f5abdf](https://github.com/branedb/branedb/commit/7f5abdf73322ba851d9fc1fd98bfa358951d8f7b), [6e92d25](https://github.com/branedb/branedb/commit/6e92d2529c6aa32525f4a1bf139c7e41fc93a8a4))
* make admin visualizer search interpretable: ranked results, scores, mode badge, similarity threshold ([15cd2db](https://github.com/branedb/branedb/commit/15cd2db132b17ca8441259aef96f2a9950c6c57f))
* unify embeddings behind one OpenAI-compatible service (server-owned) ([089f4b0](https://github.com/branedb/branedb/commit/089f4b08b5cd4a00ceb7a2925398598a0a975ba8))
* add unified embeddings service with server-side generation ([759f505](https://github.com/branedb/branedb/commit/759f5054d6d1de165ecfe43f540247bbb0e85b3d))
* server-side embedding generation for visualizer semantic search ([cce437f](https://github.com/branedb/branedb/commit/cce437f83127f72014de864e9aed67c32b0398e6))
* scaffold Vue 3 + Vite admin SPA, served in parallel at /ui ([69fe673](https://github.com/branedb/branedb/commit/69fe673ce4083c755418bd51fdf574c8ecd7c718))
* port collections, collection detail, and tokens to the Vue SPA ([d7d1d41](https://github.com/branedb/branedb/commit/d7d1d4133d45cb4d232d0c63e946671a48a084bb))
* port the visualizer into the SPA; expose llm/embeddings/generation in /health ([07444dd](https://github.com/branedb/branedb/commit/07444dd10f8a61c243ff87d461a61e8a105642dc))
* match SPA design to existing admin UI; add Graph Visualizer nav item ([38cff40](https://github.com/branedb/branedb/commit/38cff40618d7632bf20ffb76ee22e9f75e4c9345))
* rebuild SPA views with Tailwind, faithful to the original admin + restore manual ops ([2e42c79](https://github.com/branedb/branedb/commit/2e42c79c7b3c14cedd6e209a60e41497b0936efa))
* complete collection-detail modals (Bulk Import, Edit, Settings, Delete) ([cc6dc0b](https://github.com/branedb/branedb/commit/cc6dc0b2ea804308f6805ca9019b5d17fcd5818e))
* retire askama admin: the SPA is now the admin UI, served at /admin ([bb77b29](https://github.com/branedb/branedb/commit/bb77b29701acc9004ef0dc43b1c1e1ebdfd004e6), [e1244bd](https://github.com/branedb/branedb/commit/e1244bd16b94c6aab6cb02c07eb63a45749cefe9))
* improve LLM chat with richer context and bulk tools ([dcce7b2](https://github.com/branedb/branedb/commit/dcce7b21bee17f787c4971364de19b3a74d520ac))
* add temporal tools for LLM chat ([bd74eaf](https://github.com/branedb/branedb/commit/bd74eafa8b67d88801ccefaf95d348b5fd342e60))
* add UI integration for temporal and bulk LLM tools ([a71728e](https://github.com/branedb/branedb/commit/a71728e82f28cef79e2c1dfdcc164134473a803c))
* time-bucketed search output for LLM consumption ([f506d9e](https://github.com/branedb/branedb/commit/f506d9e4d766444dde852697572c148a911fa471))
* improve FTS5 search with word-based matching and camelCase tokenization ([d060dc5](https://github.com/branedb/branedb/commit/d060dc5b35cabe4527fc86e98b132243fda99263))
* add document ID search alongside FTS content search ([91ed6e9](https://github.com/branedb/branedb/commit/91ed6e9d09b73e99eb73d3fddb87254dc8e9fff5))
* add per-type search_document_id option for FTS indexing ([6ff624d](https://github.com/branedb/branedb/commit/6ff624d31b8160888efe6735f98df32297c8e0fa))
* add UI for searchable/sortable/facet field properties ([de45db7](https://github.com/branedb/branedb/commit/de45db7816be8f0300fc9610380cbf7b1d400701))
* add BraneRAG demo script for code repository import ([20650f0](https://github.com/branedb/branedb/commit/20650f0041212fab10e1d875ff88ecb6004af50f))
* add branedb-retrieval agent skill (playbook over query surface) ([1f9d0c9](https://github.com/branedb/branedb/commit/1f9d0c9e8fc782e80d9a50d2f99f24748c51ba3c))


### Performance

* cache the HNSW semantic index per collection instead of rebuilding per query ([949fa79](https://github.com/branedb/branedb/commit/949fa79889e4fcf4ebed180d74b3df13459778dd))


### Security

* harden server: secure-by-default bind + constant-time admin token compare ([152c747](https://github.com/branedb/branedb/commit/152c747650b023959718d946c0e78943d346877a))
* fix stored + DOM XSS in the graph visualizer ([0a2792f](https://github.com/branedb/branedb/commit/0a2792f8ebb0b9d4acb10b2c4cf70bcec7fe01ea))
* fix CSRF on collection-detail mutations ([cc6dc0b](https://github.com/branedb/branedb/commit/cc6dc0b2ea804308f6805ca9019b5d17fcd5818e))
* enforce scoped-token authorization ([9141a39](https://github.com/branedb/branedb/commit/9141a394d0e597450e32743e3c7b89d9c2e1335d))
* comprehensive security and release preparation audit fixes ([cdd71ca](https://github.com/branedb/branedb/commit/cdd71ca08181d5fc194b416725b724637d1369d6))


### Bug Fixes

* make multi-statement writes atomic; fix filter parser panic ([b680c28](https://github.com/branedb/branedb/commit/b680c288b817d0ec137fa8e82098ddb657e7e1e5))
* fix memory MCP 404 after collection wipe (self-heal) ([7315470](https://github.com/branedb/branedb/commit/7315470ef2e059defb18310fd725bb39eb85de1a))
* use temporary (307) redirects, not permanent (308), to avoid cached stuck redirects ([dc875c6](https://github.com/branedb/branedb/commit/dc875c688d4ab1e080fd130e7a867afc6b7cefc0))
* fix CollectionDetail crash and visualizer empty-collection ([29bba7f](https://github.com/branedb/branedb/commit/29bba7f52205a4e671deab1932d0c4e5861dfb92))
* fix visualizer sidebar links to point at the SPA ([d9fe3ee](https://github.com/branedb/branedb/commit/d9fe3ee2e86e9de55b3998a91347d3864db33564))
* fix visualizer nav arrows getting hidden by the tall search panel ([701875f](https://github.com/branedb/branedb/commit/701875f2b09212e73c4f267c60b1f79ebe7649eb))
* clarify Show All Snapshots is the unexpanded view (label) ([ef52a36](https://github.com/branedb/branedb/commit/ef52a36d08b82bf3275c1a2a304d5e3ad7499fcb))
* add dimension check to visualizer semantic search ([119eb2b](https://github.com/branedb/branedb/commit/119eb2b4ba13fee0708b1059d501f9e6e3d954a6))
* mark collection and doc_id as UNINDEXED in FTS5 table ([ffb6907](https://github.com/branedb/branedb/commit/ffb6907b9209c26f0fd012a79198f93fd690e19f))
* improve search to find document IDs with path prefixes ([8a24c4e](https://github.com/branedb/branedb/commit/8a24c4ed1df6b11e91ac729b28631632fe04dd97))
* only search document IDs when no searchable fields configured ([8322fe6](https://github.com/branedb/branedb/commit/8322fe6918df3d4ca09869a94ffd2945361592e1))
* fall back to _default/_untyped for search_document_id setting ([f6c3d4a](https://github.com/branedb/branedb/commit/f6c3d4a873cf93645bad74bb6b63a1a20d64305d))
* sync nodeLabelField when loading saved visualizer settings ([11bfe9e](https://github.com/branedb/branedb/commit/11bfe9e760acb362ee57332161ab29141e912e9b))
* preserve temporal_enabled when saving schema ([844a0f1](https://github.com/branedb/branedb/commit/844a0f1749d97103ba67fc47dfa3500890f8dad4))
* add Content-Type header to analyzeTypes request ([9eae477](https://github.com/branedb/branedb/commit/9eae47716fdcb853b5749b1895fde47cea5f226c))
* improve blank snapshot fallback to check HEAD correctly ([6b6ffbb](https://github.com/branedb/branedb/commit/6b6ffbbe0db0eba3d4c32933cfddbf17d5442184))
* LLM search now uses same snapshot filtering as regular search ([1f694b8](https://github.com/branedb/branedb/commit/1f694b8d871e51921986db1c5eda55f904932a8b))
* use server-provided first appearance timestamps for snapshot filtering ([cc3c57f](https://github.com/branedb/branedb/commit/cc3c57f62b2b7fb9c0b7bc0e54478c2513d6acdd))
* sort snapshots by effective_at for proper temporal ordering ([e8d9bdf](https://github.com/branedb/branedb/commit/e8d9bdf16ffd77313ededeb53c2a77a0f36b7933))
* improve LLM registration date accuracy and viewport centering ([ad98b5a](https://github.com/branedb/branedb/commit/ad98b5a0bd004533c0eecbeaeea8aa692358751b))
* guard visualizer search/navigation against race conditions ([0a11745](https://github.com/branedb/branedb/commit/0a1174555b73e1f2091a81cc98b87d9892ddc3fc), [db26f6c](https://github.com/branedb/branedb/commit/db26f6c1f36a65be3077d76f747bdcf5a76ae846))
* add search debouncing to prevent rapid search chaos ([a2ef073](https://github.com/branedb/branedb/commit/a2ef0735d54acc6780d4379dbaa8843c9ba1fdc1))
* fix flaky HNSW test: assert ANN guarantees, not exact result count ([b1c720a](https://github.com/branedb/branedb/commit/b1c720a309fb3c1e25e46f94cd4622c3f0fc68e1))


### Documentation

* document semantic-search-by-text and report-generation REST endpoints ([6c95006](https://github.com/branedb/branedb/commit/6c950067b46785e9fd32b3a8bf9bbe0c450a159a))
* docs pass: admin UI page, fixed UI build steps, and a memory MCP skill ([1ed2d43](https://github.com/branedb/branedb/commit/1ed2d43db34bf71aa0cedc06dc75fd109580eeec))
* docs pass: reposition (engine-first), document providers + agent memory, fix stale references ([d4217d1](https://github.com/branedb/branedb/commit/d4217d1b6d6ba92c01b5409fac8346f8bcdaf866))
* add semantic search documentation to end-user guides ([01dcf68](https://github.com/branedb/branedb/commit/01dcf6869f0fb1c00616a233ba9a873e0ba1f20c))
* add semantic search implementation plan and architecture design ([6f4ad0e](https://github.com/branedb/branedb/commit/6f4ad0e1e891802160a50d1bf8be5ba8692aaabe), [adac7ce](https://github.com/branedb/branedb/commit/adac7cea4ff220ac9a4a15d51deedec950d24966))
* add Paper 8 - Temporal Web Graphs for SEO / Temporal Semantic Search ([964ab4f](https://github.com/branedb/branedb/commit/964ab4f02e01bea781fbd0a289d3402595d7ab9c), [92c5ed9](https://github.com/branedb/branedb/commit/92c5ed96631229d0bd7411c66cf8b8b23d99e3d1))
* merge Temporal LoRA into Paper 7, renumber papers ([ce721d4](https://github.com/branedb/branedb/commit/ce721d4bfae63768a135e908d778aa6a4ab9a57d))


### Maintenance

* separate commercial components from OSS core ([516d6db](https://github.com/branedb/branedb/commit/516d6dbbd8985956e2eec3d90d82173e912c08d2))
* make commercial CLI and web self-contained (decouple from removed core) ([d3a275a](https://github.com/branedb/branedb/commit/d3a275aefcd254dce6e61e1aff8e48888c94c651))
* remove commercial/ folder (licensing stack moved to separate archive) ([10008d3](https://github.com/branedb/branedb/commit/10008d32d680dfac5a4520aa3a757407a501cde6))
* clean up compiler warnings ([9141a39](https://github.com/branedb/branedb/commit/9141a394d0e597450e32743e3c7b89d9c2e1335d))

## [0.4.1](https://github.com/branedb/branedb/compare/branedb-v0.4.0...branedb-v0.4.1) (2025-12-27)


### Bug Fixes

* remove redundant rename step in release workflow ([b57d8b9](https://github.com/branedb/branedb/commit/b57d8b9528348cdd6ce38e037aadf6f26c44fcfc))
* remove redundant rename step in release workflow ([542d71d](https://github.com/branedb/branedb/commit/542d71d08b855fc9793161bc1415b403284f20dd))

## [0.4.0](https://github.com/branedb/branedb/compare/branedb-v0.3.0...branedb-v0.4.0) (2025-12-27)


### Features

* add string toggle, diff UI, and filtering controls ([9cab005](https://github.com/branedb/branedb/commit/9cab005338ff56700d3af7e8fa6eaa2d74c0dec7))
* add string toggle, diff UI, and filtering controls ([689da29](https://github.com/branedb/branedb/commit/689da290e0c9215308e86c1148acd7a4c5578d5a))
* add temporal demo import script with multi-round company evolution ([5a42d35](https://github.com/branedb/branedb/commit/5a42d35850d38af826b313c6fe92cf57eea303bb))
* add temporal demo import script with multi-round company evolution ([a3a66f6](https://github.com/branedb/branedb/commit/a3a66f65127fc6f0435cef8d56d42b5d163e4bec))
* add temporal visualization generator script ([55e6bc0](https://github.com/branedb/branedb/commit/55e6bc0a9178fbfc642ffba949eeef8d974ceaa2))
* add temporal visualization generator script ([49da4c7](https://github.com/branedb/branedb/commit/49da4c72515845fb011e017c37165651b2f4b701))


### Bug Fixes

* don't collapse expanded diff on re-click, double node inspector … ([27fe701](https://github.com/branedb/branedb/commit/27fe701bf49c5ba2e6d15e493038f6417a2be4cb))
* don't collapse expanded diff on re-click, double node inspector height ([1543ad9](https://github.com/branedb/branedb/commit/1543ad9d011adaf2dce9b59e85078340885246cb))
* improve string UX - show all button, hover area, filter behavior ([3061a73](https://github.com/branedb/branedb/commit/3061a73565162155c7e80f48342ac5febd1cb0c7))
* improve string UX - show all button, hover area, filter behavior ([bf7582c](https://github.com/branedb/branedb/commit/bf7582c8bb832057f25132106735250ac4d869fc))
* include related collection docs (TOL) in brane visualization ([a7b40d6](https://github.com/branedb/branedb/commit/a7b40d64697d1132fa06e61cd3b0a3bd8aecebf1))
* include related collection docs (TOL) in brane visualization ([7f6d41f](https://github.com/branedb/branedb/commit/7f6d41f019fee1d6afb6d610ef4984d4c2770836))
* use existing visualize-temporal.js instead of custom script ([fbc94fc](https://github.com/branedb/branedb/commit/fbc94fce832beaaf2d0c5579b03192b2c4e446eb))
* use existing visualize-temporal.js instead of custom script ([a7a3c8f](https://github.com/branedb/branedb/commit/a7a3c8f64776cf60dfa1eae4c8de501ee38ac98f))
* use TOL 2008 classification which matches PRH company data ([47e5a9f](https://github.com/branedb/branedb/commit/47e5a9f65a2e329392dba886fff61684d63e0d80))
* use TOL 2008 classification which matches PRH company data ([bcfb9de](https://github.com/branedb/branedb/commit/bcfb9de5ee465cd38c2f91e0a0da4834c1c389d0))
* visualize-temporal.js multi-collection support and dynamic legend ([bb852ea](https://github.com/branedb/branedb/commit/bb852ea69a008d9fa323a25a3064f329c49de78f))
* visualize-temporal.js multi-collection support and dynamic legend ([2b01ee5](https://github.com/branedb/branedb/commit/2b01ee5edbb3775e0fc1d808ecb64c572dbd1041))

## [0.3.0](https://github.com/branedb/branedb/compare/branedb-v0.2.0...branedb-v0.3.0) (2025-12-27)


### Features

* add getEdges to Node bindings and edge extraction tests ([02045f4](https://github.com/branedb/branedb/commit/02045f4f805e474ba4870791ad17936b2d14e66d))
* add getEdges to Node bindings and edge extraction tests ([6f95a5f](https://github.com/branedb/branedb/commit/6f95a5f2e3795dd3cffe4a69fbc658a16d47ec31))
* add listDocumentsAt for temporal visualization ([26e5eca](https://github.com/branedb/branedb/commit/26e5eca99f108c208a5fbd6811fa04245ccffdfb))
* add listDocumentsAt for temporal visualization ([4a2d344](https://github.com/branedb/branedb/commit/4a2d34458a7817e12b7a996f51b97e5d3cfda283))
* add node size dropdown to visualizer ([4e1da9d](https://github.com/branedb/branedb/commit/4e1da9da4503a67346ec546bffffb64437942100))
* add node size dropdown to visualizer ([a2b7c93](https://github.com/branedb/branedb/commit/a2b7c934b45f973eefd5af0a1583e8b37844f53a))
* add node size selector and improve default zoom ([c3956d4](https://github.com/branedb/branedb/commit/c3956d4eff961e8749acb65db3baa69a2c5b788f))
* add node size selector and improve default zoom ([b68845b](https://github.com/branedb/branedb/commit/b68845bef8b6b51c761825472eaa526d9410d2db))
* add PRH company import script ([3f62f15](https://github.com/branedb/branedb/commit/3f62f15659e941426798354eb15ae12a47afc45f))
* add synthetic schema library evolution demo ([b5814c2](https://github.com/branedb/branedb/commit/b5814c2a89203462a52fd664a7ae35e0b4e3c920))
* add synthetic schema library evolution demo ([609001d](https://github.com/branedb/branedb/commit/609001daad3f4e10c58117fecc7d7705eb0a0723))
* add temporal visualizer with mock codebase data ([656e9be](https://github.com/branedb/branedb/commit/656e9be1faf157014bbb35f94ea4bf38ed0a857b))
* add temporal visualizer with mock codebase data ([d2a8ffb](https://github.com/branedb/branedb/commit/d2a8ffb03cd90509825f14c326cc9379ef2d0d0a))
* add temporal visualizer with mock codebase data ([ca11973](https://github.com/branedb/branedb/commit/ca11973fdca28e3764763e528889c74950f379fa))
* add Time Machine style 3D perspective to brane visualization ([60cbaa1](https://github.com/branedb/branedb/commit/60cbaa1acdc5de9f59a0e26b0134b5f2bcee54c5))
* add Time Machine style 3D perspective to brane visualization ([61ca353](https://github.com/branedb/branedb/commit/61ca35396b102aee5fce98bd800ad9868dcdfb1b))
* add TOL classification import script ([260e107](https://github.com/branedb/branedb/commit/260e10784bf2bb705f2a57af1df899eb6bed86ab))
* add Zod repository import scripts for demo graph ([5a5a7ab](https://github.com/branedb/branedb/commit/5a5a7ab9cc1f01a535d7409ab769439c4cdfc0ee))
* add Zod repository import scripts for demo graph ([a88c93d](https://github.com/branedb/branedb/commit/a88c93d0f97d9bc795a9737e3fe8fbd7753d1e13))
* carousel-style brane navigation with centered active brane ([d779133](https://github.com/branedb/branedb/commit/d77913319e9e1afb69655565d9784db2b144c927))
* carousel-style brane navigation with centered active brane ([bea4906](https://github.com/branedb/branedb/commit/bea4906d0cb507c2b8e2a085ed4aabeceeb3333e))
* enhance string visualization with animation and fading ([c803225](https://github.com/branedb/branedb/commit/c803225bfef74d5d8d5b28e074184880bc094a34))
* enhance string visualization with animation and fading ([2ef8082](https://github.com/branedb/branedb/commit/2ef8082f14c251525081587986ce62e30f616535))
* implement search-driven workflow for temporal visualizer ([aee9718](https://github.com/branedb/branedb/commit/aee97187ddb6e68fdacae00ff7d2ead37f3f5aa9))
* implement search-driven workflow for temporal visualizer ([60f9a1a](https://github.com/branedb/branedb/commit/60f9a1a960b99530adca3511a09c508e267e31ab))
* implement side-by-side brane visualization ([70485f5](https://github.com/branedb/branedb/commit/70485f54835ee865841c7bd09dc23ca56a9c91fb))
* implement side-by-side brane visualization ([b3e955f](https://github.com/branedb/branedb/commit/b3e955f81a63b212283a90aa09da03339021109e))
* implement temporal features (branes & strings) ([06916a4](https://github.com/branedb/branedb/commit/06916a42347d80f16ee9f0692c92122f4ed47e2d))
* implement temporal features (branes & strings) ([d1117b9](https://github.com/branedb/branedb/commit/d1117b9ce9633b8e8d7bb7e1c6c517446aab87ef))
* improve carousel layout and string visualization ([e258503](https://github.com/branedb/branedb/commit/e25850344485931df61c63d13bb0a216a069bc4d))
* improve carousel layout and string visualization ([ae0b400](https://github.com/branedb/branedb/commit/ae0b40058dba5ec2b2b6e1537dd58ffb818e4160))
* rebuild temporal visualizer with Three.js 3D rendering ([12b4c45](https://github.com/branedb/branedb/commit/12b4c452c607279e2dd06c29442365256b056f4a))
* rebuild temporal visualizer with Three.js 3D rendering ([b0a437f](https://github.com/branedb/branedb/commit/b0a437f9848348c5e14ab6f1dd7a856dad54173a))
* redesign temporal visualizer with proper brane/string concept ([b78d55f](https://github.com/branedb/branedb/commit/b78d55f2e09dfb8b950b2833c5de7ed626edc322))
* search-driven visualizer with blank canvas start ([99261b9](https://github.com/branedb/branedb/commit/99261b9d555bd738ebdcfcc4fdfc954482bfc9d8))
* search-driven visualizer with blank canvas start ([df6bf08](https://github.com/branedb/branedb/commit/df6bf083d64377d849c54ec64fa015a8986ddb88))
* update TOL import script for Statistics Finland API format ([1c7803d](https://github.com/branedb/branedb/commit/1c7803d1c30a526a6985a565412f40e9ab3e926c))


### Bug Fixes

* apply cargo fmt formatting ([239693e](https://github.com/branedb/branedb/commit/239693edec2e0bd8271e58d5fc8c48b7fa02c051))
* apply cargo fmt formatting ([ecb5233](https://github.com/branedb/branedb/commit/ecb52335a64659f762c526468f7247db2f7b10aa))
* clip both string endpoints to panel boundaries ([3100cfd](https://github.com/branedb/branedb/commit/3100cfdf009d9fc519c120780b11da0bcb0bc619))
* clip both string endpoints to panel boundaries ([2961cea](https://github.com/branedb/branedb/commit/2961cea2698eec68ad3088a5d7c4a1195c338854))
* clip strings to brane panel boundaries ([c5bbf2f](https://github.com/branedb/branedb/commit/c5bbf2fb0acad89907295c3c14dd6e39e20bd1f7))
* clip strings vertically to graph area (excludes header) ([b5b7290](https://github.com/branedb/branedb/commit/b5b7290bcb5eceaf0ba6252b5934fe8d9d51f100))
* clip strings vertically to graph area (excludes header) ([84a05fe](https://github.com/branedb/branedb/commit/84a05fe48d0680ac5c340fdd2d82668b958a2fed))
* correct indentation in renderFilteredBranes function ([be904cf](https://github.com/branedb/branedb/commit/be904cf0fa157b2dceecba7ad547b31d8bf1a13c))
* correct indentation in renderFilteredBranes function ([ca757a6](https://github.com/branedb/branedb/commit/ca757a6d84e0df6f072263a106bc484ac7f70c7b))
* correct string coordinate calculations using getBoundingClientRect ([90467d9](https://github.com/branedb/branedb/commit/90467d9f965ccbb36d51ebcac907dc8d2bfc3a77))
* correct string coordinate calculations using getBoundingClientRect ([9a3ed99](https://github.com/branedb/branedb/commit/9a3ed99b62b973a20978f81e61a9de54a827b3c6))
* expand() now returns edges when all nodes are seeded ([979ec76](https://github.com/branedb/branedb/commit/979ec7693d9b101215f22974c21d7a235542745c))
* expand() now returns edges when all nodes are seeded ([996cbae](https://github.com/branedb/branedb/commit/996cbae68ed73680d2500fa4cbffda77b9962193))
* increase arrow size and visibility in visualizer ([9345a5d](https://github.com/branedb/branedb/commit/9345a5d68d2cbb58a6ee302f8f9408764666f877))
* increase arrow size and visibility in visualizer ([2c7bb3f](https://github.com/branedb/branedb/commit/2c7bb3f27e924f71a52cb59115ffb4e0d811af80))
* node sizing by connections, PageRank computation, arrow positioning ([79eb392](https://github.com/branedb/branedb/commit/79eb392372d3d91dc7f6b90084d7ef4d72d72911))
* node sizing by connections, PageRank computation, arrow positioning ([accaf29](https://github.com/branedb/branedb/commit/accaf29fd34efcc37668eb4e17546781b14fdddf))
* remove unnecessary to_string() in format args (clippy) ([41c0ae5](https://github.com/branedb/branedb/commit/41c0ae5c2e48c44a80c1cf417b1ea0a14a1b71f3))
* remove unnecessary to_string() in format args (clippy) ([b830814](https://github.com/branedb/branedb/commit/b830814e206a8ee14404a1e6729e61edf2aab027))
* resolve clippy warnings (collapsible match, recursion) ([f2cd91a](https://github.com/branedb/branedb/commit/f2cd91a3004aa59cee97af711ae1acac3aefcefc))
* resolve clippy warnings (collapsible match, recursion) ([72b18a4](https://github.com/branedb/branedb/commit/72b18a455ed226ecf1c877f66fd5386dcfde4358))
* restore dynamic node sizing (fixed/connections/pagerank) ([4f5cd01](https://github.com/branedb/branedb/commit/4f5cd01440868824a7b86b43f8c2da40b6d886bf))
* restore dynamic node sizing (fixed/connections/pagerank) ([c1e8f3c](https://github.com/branedb/branedb/commit/c1e8f3cd77c3b4846dbfa5e32370a0ee72a31f0f))
* restore full functionality to temporal visualizer ([a298cc8](https://github.com/branedb/branedb/commit/a298cc8f910df09c45e2578ceab8c76395f7d903))
* restore full functionality to temporal visualizer ([4b91c79](https://github.com/branedb/branedb/commit/4b91c79533e3406a625aef2a6c2509358e6681a1))
* smooth string transitions when navigating carousel ([1f857e6](https://github.com/branedb/branedb/commit/1f857e63648f0f4ea1fcba87515b0df46eb9fd52))
* strings now connect individual nodes between adjacent branes ([d4a2e83](https://github.com/branedb/branedb/commit/d4a2e832cd0d2f8e293c25db69827d70c2eed467))
* strings now connect individual nodes between adjacent branes ([60dea82](https://github.com/branedb/branedb/commit/60dea82b91f4243ee05a0d807741c18115312f67))
* update strings in real-time during zoom/drag/simulation ([fe2c1df](https://github.com/branedb/branedb/commit/fe2c1df9302ceea15a43726da4a5917a0c12d8e0))
* update strings in real-time during zoom/drag/simulation ([f2fcf76](https://github.com/branedb/branedb/commit/f2fcf76b61599e1cbd092fdf1b592d3f53761fa6))
* visualizer live search and edge rendering ([d0c9e55](https://github.com/branedb/branedb/commit/d0c9e554fde772a80bac7375661da9aba0bc7e8e))
* visualizer live search and edge rendering ([523f013](https://github.com/branedb/branedb/commit/523f013ee9e1259862b21c8fbeb0a4ead85a2949))
* visualizer rendering and add autocomplete ([9d40429](https://github.com/branedb/branedb/commit/9d40429f18419075463cf3dabc772592b6e0c6b9))
* visualizer rendering and add autocomplete ([5190689](https://github.com/branedb/branedb/commit/51906897a101a010257db94ae0cbe2b1184656e1))


### Documentation

* add competitive analysis and semantic git vision ([4a1568e](https://github.com/branedb/branedb/commit/4a1568ee93025b7a4cf1fd1f9196988f7f8bb3be))
* add competitive analysis and semantic git vision ([67af6f7](https://github.com/branedb/branedb/commit/67af6f7825c047288557d201ec336cae59136ddd))
* add temporal graph RAG design document ([fca7ab0](https://github.com/branedb/branedb/commit/fca7ab07051769157643e401eb38ea990607a7fd))
* expand temporal graph RAG design with SaaS architecture ([a9acaad](https://github.com/branedb/branedb/commit/a9acaad268943b1ed77f845c752f2842d3332429))

## [0.2.0](https://github.com/branedb/branedb/compare/branedb-v0.1.0...branedb-v0.2.0) (2025-12-26)


### Features

* add bulk import optimization with transaction batching ([b90672a](https://github.com/branedb/branedb/commit/b90672a958333bd5f3e5a2738cc4ebc620f16326))
* add bulk import optimization with transaction batching ([c58fc70](https://github.com/branedb/branedb/commit/c58fc706250b61192599487bc188985a261b732a))


### Bug Fixes

* format server code ([0fb06c7](https://github.com/branedb/branedb/commit/0fb06c74a3a4aacfde3ade2aa6d6bd9f57d7c294))
* simplify release-please config ([cab4b31](https://github.com/branedb/branedb/commit/cab4b31fd52f796bcc555e8f3e6e6dc898af08d7))
* use strip_prefix per clippy suggestion ([fbec939](https://github.com/branedb/branedb/commit/fbec939dc0504ed0f408fe561e401b10f26b6594))
* use strip_prefix per clippy suggestions ([308f95d](https://github.com/branedb/branedb/commit/308f95dc039c32039c321bf8034547b9daa28ba6))
