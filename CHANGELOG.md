# Changelog

## [1.0.0](https://github.com/branedb/branedb/compare/branedb-v0.4.1...branedb-v1.0.0) (2025-12-28)


### ⚠ BREAKING CHANGES

* This renames the temporal versioning terminology to use clearer, more intuitive names:

### refactor

* rename Brane/String to Snapshot/Delta for clearer API ([5eb9616](https://github.com/branedb/branedb/commit/5eb9616f5eff92d603dc71d0d1b90b4e0c597cc2))


### Features

* add BraneBuilder and runtime cache control APIs ([73780d2](https://github.com/branedb/branedb/commit/73780d2c66c85615ddf199c26e06854a0874054d))
* add performance reporting to temporal demo import script ([6860c28](https://github.com/branedb/branedb/commit/6860c2898fc4fbabee0e49da459b9dfc72796709))
* expose cache configuration in Node.js bindings ([991e375](https://github.com/branedb/branedb/commit/991e3750f7aaa6abeab59317cf175b234a88e356))
* implement advanced temporal graph RAG features ([7474a94](https://github.com/branedb/branedb/commit/7474a94df5f5177a8501052fcd76d742c763527a))
* implement advanced temporal graph RAG features ([d74260b](https://github.com/branedb/branedb/commit/d74260b75ef23972452af5eabd7809f5d739c7fc))
* implement memory optimization strategy (Tier 1 & 2) ([e61129e](https://github.com/branedb/branedb/commit/e61129e4cb312d5416bbe9ec36c6d3257b275391))
* implement Phase 3 in-memory acceleration ([ccb2894](https://github.com/branedb/branedb/commit/ccb289448ff539ecb8b524264e5e3ad39b2c85cb))
* implement storage optimization with materialization points ([303a42f](https://github.com/branedb/branedb/commit/303a42f70d9af52b7a95fe36ed93b36fd7b1e4c7))
* implement storage optimization with materialization points ([4a39350](https://github.com/branedb/branedb/commit/4a393505572a66c99ac0bcd9fa0d3cfa4e18ab13))


### Bug Fixes

* reduce function arguments to satisfy clippy too_many_arguments ([7a5099f](https://github.com/branedb/branedb/commit/7a5099f735478434aab3d968274a513319b06b07))
* update visualizer and demo script for Snapshot/Delta API ([a170cc1](https://github.com/branedb/branedb/commit/a170cc160a9a2a111d80b8060c38b9557d53b365))
* use entry API instead of contains_key + insert for clippy ([f3f7c7c](https://github.com/branedb/branedb/commit/f3f7c7c003a074a9d20267a8419fa3c2d029a15a))
* use entry API instead of contains_key + insert for clippy ([48d40ac](https://github.com/branedb/branedb/commit/48d40ac2fe5d551c7fbb907a32c48d86a4456843))


### Performance

* use bulkUpsert for all company import rounds ([8ae2758](https://github.com/branedb/branedb/commit/8ae275857faca0e395da2e4662e9c6aedde1be65))
* use bulkUpsert for all company import rounds ([637b7c2](https://github.com/branedb/branedb/commit/637b7c2b8f22cad04e921b0900306f8f61e53faf))


### Documentation

* add memory optimization design document ([89e9565](https://github.com/branedb/branedb/commit/89e95654021324c837559426792c77c43c85ea9c))
* add memory optimization design document ([79f9801](https://github.com/branedb/branedb/commit/79f980150e2804ab4583c4b9575baa7a184bab14))
* update memory optimization design doc with implementation status ([7b501fc](https://github.com/branedb/branedb/commit/7b501fc2052459ec28d46ad919b20d33ae464ebf))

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
