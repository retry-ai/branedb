# BraneDB Design Documents

This folder contains design documents, whitepapers, and research materials for BraneDB.

## Document Hierarchy

### External-Facing Documents

| Document | Purpose | Audience |
|----------|---------|----------|
| **[whitepaper-branedb.md](./whitepaper-branedb.md)** | Comprehensive white paper for YC, investors, and customers | Business + Technical |
| **[research-paper-outline.md](./research-paper-outline.md)** | Academic paper outline for VLDB/SIGMOD submission | Academic |

### Technical Reference

| Document | Purpose | Audience |
|----------|---------|----------|
| **[ml-innovations.md](./ml-innovations.md)** | Detailed ML innovation specifications | ML Engineers, Researchers |
| **[temporal-graph-rag.md](./temporal-graph-rag.md)** | BraneRAG architecture and design | Engineers |
| **[semantic-git-branehub.md](./semantic-git-branehub.md)** | GitHub/GitLab integration design | Engineers |
| **[memory-optimization.md](./memory-optimization.md)** | Memory and performance optimization | Engineers |
| **[THESIS-web-seismograph.md](./THESIS-web-seismograph.md)** | The Web Seismograph argument: the design theorem, its failure conditions, evidence plan (~15 min) | Reviewers, funders, partners |
| **[DESIGN-web-seismograph.md](./DESIGN-web-seismograph.md)** | Web Seismograph architecture + delivery spec (155k `.fi` pilot) | Engineers, Researchers |

## Document Relationships

```
whitepaper-branedb.md (main white paper)
├── Summarizes: ml-innovations.md
├── References: temporal-graph-rag.md
└── Informs: research-paper-outline.md

ml-innovations.md (ML technical reference)
├── Full specifications for 5 ML innovations
├── Training procedures, architectures, metrics
└── Basis for academic publications

research-paper-outline.md (academic paper)
├── Derived from: whitepaper + ml-innovations
├── Target: VLDB/SIGMOD 2026
└── Spin-off papers: ACL, SIGIR, NeurIPS
```

## Version Status

| Document | Version | Status |
|----------|---------|--------|
| whitepaper-branedb.md | 0.1 | Draft |
| ml-innovations.md | 0.1 | Proposal |
| research-paper-outline.md | 0.1 | Outline |
| temporal-graph-rag.md | - | Draft |
| semantic-git-branehub.md | - | Draft |
| memory-optimization.md | - | Draft |
| THESIS-web-seismograph.md | 0.5 | Draft |
| DESIGN-web-seismograph.md | 0.10 | Draft |

## Contributing

When adding new design documents:
1. Use descriptive filenames (e.g., `feature-name.md`)
2. Include version/status header
3. Update this README
4. Cross-reference related documents
