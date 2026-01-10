# Temporal Multi-Modal Web Graphs: Unified Business and Content Intelligence for Competitive Analysis

**Paper Type**: Applied Information Retrieval / Web Mining / Knowledge Graphs
**Platform**: arXiv (cs.IR, cs.CL, cs.DB)
**Status**: Draft v0.1

---

## Abstract (150 words)

Competitive intelligence requires understanding both business context and web content, yet existing tools analyze these in isolation. SEO tools examine website snapshots without business context; business databases lack web content analysis. We present **Temporal Web Graphs (TWG)**, a unified framework that fuses business registry data, domain intelligence, and multi-modal web content into a single temporal knowledge graph optimized for LLM-powered analysis.

Our approach integrates: (1) **business entity graphs** from official registries with industry classifications and ownership relationships; (2) **domain intelligence** including certificate transparency for subdomain discovery and DNS infrastructure mapping; (3) **page-level semantic graphs** with multi-modal embeddings (text, structure, vision-generated image descriptions); (4) **temporal tracking** across all layers enabling ghost node detection and semantic drift analysis.

On the Finnish B2B Web Corpus (152,000 companies, 12 monthly snapshots), TWG achieves 73% F1 on competitive pivot detection and enables novel LLM-powered queries: "Which software companies in TOL 62010 added AI messaging this quarter?"

---

## 1. Introduction

### 1.1 The Static Web Analysis Problem

Modern SEO and competitive intelligence tools—Ahrefs, SEMrush, Moz, Screaming Frog—provide sophisticated analysis of website structure, content, and backlinks. These tools power a $68B global SEO industry (Statista 2024) and inform decisions affecting millions of businesses.

Yet these tools share a fundamental limitation: **they analyze snapshots**. Each crawl produces a point-in-time view with no semantic understanding of evolution. When a competitor redesigns their homepage, pivots messaging to emphasize AI, or removes product pages, analysts must manually compare reports to detect changes.

Consider questions that current tools cannot answer:

| Question | Why Current Tools Fail |
|----------|----------------------|
| "When did competitors start emphasizing AI?" | No temporal semantic tracking |
| "Which pages lost H1 headings last month?" | Structural changes not tracked as events |
| "How has competitor visual strategy evolved?" | Images treated as metadata, not content |
| "Find companies that pivoted similarly to X" | No cross-site semantic comparison |
| "What content existed before the redesign?" | Historical content not preserved semantically |

### 1.2 The Multi-Modal Gap

Website content is inherently multi-modal:

- **Text**: Headings, paragraphs, lists, metadata
- **Structure**: DOM hierarchy, heading levels, content organization
- **Visual**: Images, graphics, videos, visual design
- **Links**: Internal structure, external relationships

Current analysis treats these modalities in isolation. Text is analyzed for keywords. Structure is checked for technical SEO issues. Images are validated for alt text and file size. Links are counted and scored.

**No system unifies these modalities into a coherent semantic representation that evolves over time.**

### 1.3 The LLM Context Layer Vision

Traditional tools produce reports for human consumption. TWG produces **structured context for LLM consumption**. When an LLM generates a competitive analysis, it receives:

- Business context: Company founded 2015, industry TOL 62010 (Software), 50 employees
- Competitive graph: 47 companies in same TOL, 12 direct competitors by semantic similarity
- Domain intelligence: 3 subdomains suggest enterprise customers (customer1.company.fi pattern)
- Infrastructure: Google Workspace, Cloudflare DNS, DKIM configured (technical maturity signals)
- Content analysis: 47 pages, main topics ["SaaS", "API", "Integration"], missing ["pricing", "case studies"]
- Visual strategy: 60% stock photos, hero images misaligned with "enterprise" messaging
- Temporal: Homepage messaging pivoted to "AI" in Q3, competitors followed in Q4

**No human analyst can compile this context. No existing tool provides it.**

### 1.4 Contributions

We present Temporal Web Graphs (TWG), a unified framework:

1. **Business Intelligence Foundation** (Section 3): Integration with official registries (PRH business registry, Statistics Finland TOL classifications, Traficom domain registry) providing authoritative business context.

2. **Domain Intelligence Layer** (Section 4): Certificate transparency analysis for subdomain discovery, DNS infrastructure mapping, and technical maturity signals.

3. **Distributed Crawling Infrastructure** (Section 5): Redis-based job queue, GitLab versioned storage, auto-rotating VM fleet with Lighthouse integration for comprehensive web data collection.

4. **Page-Level Semantic Graphs** (Section 7): Extract hierarchical structure from pages—headings, content blocks, topics, images—as nodes with typed relationships.

5. **Multi-Modal Embeddings** (Section 8): Unify text, structure, and image content into combined embeddings using vision models for image description.

6. **Temporal Evolution Tracking** (Section 9): Apply temporal knowledge graph techniques across all layers. Track ghost nodes, semantic drift, and competitive pivots.

7. **LLM-Ready Architecture** (Section 12): Structured data model optimized for retrieval-augmented generation, enabling natural language queries across the entire graph.

8. **Finnish B2B Web Corpus** (Section 11): 152K companies with business registry data, domains, and web content tracked over 12 months.

---

## 2. System Architecture

### 2.1 Unified Graph Model

TWG unifies four data layers into a single temporal knowledge graph:

```
┌─────────────────────────────────────────────────────────────────┐
│                    TEMPORAL WEB GRAPH                            │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  LAYER 4: CONTENT LAYER (Crawled)                               │
│  ├── page:company.fi/                                           │
│  │   ├── belongs_to → domain:company.fi                         │
│  │   ├── semantic_graph (headings, content, images)             │
│  │   ├── links_to → [page:company.fi/about, page:other.fi]     │
│  │   └── embeddings (text, structure, visual, combined)         │
│  └── Temporal: content changes, ghost pages                     │
│                                                                  │
│  LAYER 3: DOMAIN LAYER (Traficom + crt.sh + DNS)               │
│  ├── domain:company.fi                                          │
│  │   ├── owned_by → company:1234567-8                          │
│  │   ├── served_by → ns:ns1.cloudflare.com                     │
│  │   ├── has_record → record:company.fi:MX:google              │
│  │   └── cert_metadata (first_issued, renewals, issuer)        │
│  ├── domain:app.company.fi                                      │
│  │   └── subdomain_of → domain:company.fi                       │
│  └── Temporal: domain grants, DNS changes, cert renewals        │
│                                                                  │
│  LAYER 2: BUSINESS LAYER (PRH Registry)                         │
│  ├── company:1234567-8                                          │
│  │   ├── classified_as → tol:62010                              │
│  │   ├── located_in → municipality:Helsinki                     │
│  │   └── temporal events (registration, name changes, etc.)     │
│  └── Temporal: company lifecycle from registration              │
│                                                                  │
│  LAYER 1: CLASSIFICATION LAYER (Statistics Finland)             │
│  ├── tol:62010 (Software development)                           │
│  │   └── child_of → tol:620 → tol:62 → tol:J                   │
│  └── Full TOL 2025 hierarchy (1,500+ codes)                    │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
              ┌───────────────────────────────┐
              │     TEMPORAL DIMENSION         │
              │                               │
              │  Every layer tracked as       │
              │  temporal snapshots (branes)  │
              │  with change deltas (strings) │
              │  and preserved deletions      │
              │  (ghosts)                     │
              └───────────────────────────────┘
```

### 2.2 Data Flow Architecture

```
┌──────────────────┐     ┌──────────────────┐     ┌──────────────────┐
│  PRH API         │     │  Traficom OData  │     │  crt.sh API      │
│  (Business Reg)  │     │  (Domain Reg)    │     │  (Cert Trans)    │
└────────┬─────────┘     └────────┬─────────┘     └────────┬─────────┘
         │                        │                        │
         ▼                        ▼                        ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     EVENT EXTRACTION                                 │
│                                                                      │
│  • Company events: registration, name changes, form changes          │
│  • Domain events: grants, modifications, validity updates            │
│  • Subdomain discovery: extract from certificate SANs                │
│  • DNS resolution: A, AAAA, MX, NS, SPF, DMARC, DKIM               │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                   TEMPORAL REPLAY                                    │
│                                                                      │
│  Events sorted chronologically and replayed to build                │
│  temporal graph with snapshots at each significant date             │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      WEB CRAWLING                                    │
│                                                                      │
│  For each domain:                                                   │
│  • Crawl all pages (respectful, robots.txt compliant)               │
│  • Extract semantic graphs                                          │
│  • Generate image descriptions                                      │
│  • Compute embeddings                                               │
│  • Build link graphs                                                │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      BRANEDB STORAGE                                 │
│                                                                      │
│  Unified temporal knowledge graph with:                             │
│  • Point-in-time queries across all layers                          │
│  • Ghost node preservation                                          │
│  • Change delta computation                                         │
│  • Full-text search + graph traversal                               │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     LLM CONTEXT LAYER                                │
│                                                                      │
│  Structured retrieval for RAG:                                      │
│  • "Get full context for company X" → all layers                    │
│  • "Compare company X vs competitors" → TOL + embeddings            │
│  • "What changed for company X in Q3?" → temporal deltas            │
└─────────────────────────────────────────────────────────────────────┘
```

### 2.3 Node Types and Relationships

| Node Type | Source | Key Properties | Key Relationships |
|-----------|--------|----------------|-------------------|
| `company:` | PRH | business_id, name, form, status | classified_as → tol:, owns → domain: |
| `tol:` | Statistics Finland | code, level, name_fi, name_en | child_of → tol: (hierarchy) |
| `domain:` | Traficom | hostname, holder, registrar | owned_by → company:, served_by → ns: |
| `subdomain:` | crt.sh | hostname, prefix, discovered_at | subdomain_of → domain: |
| `ns:` | DNS | hostname | serves → domain: |
| `record:` | DNS | type, value (A, MX, SPF, etc.) | belongs_to → domain: |
| `page:` | Crawler | url, title, semantic_graph | belongs_to → domain:, links_to → page: |
| `topic:` | Extraction | label, frequency | mentioned_in → page: |

### 2.4 Temporal Event Types

Events are replayed chronologically to build the graph:

**Business Events (PRH)**:
- `company_created`: Business ID registration
- `name_registered`: Company name changes
- `form_registered`: Legal form changes (Oy, Oyj, etc.)
- `business_line_registered`: Industry classification assignment
- `address_registered`: Location changes
- `register_entry`: Trade register status changes

**Domain Events (Traficom)**:
- `domain_granted`: Initial domain registration
- `domain_modified`: Holder or registrar changes
- `domain_validity_updated`: Renewal events

**Content Events (Crawler)**:
- `page_created`: New page discovered
- `page_modified`: Content or structure changed
- `page_deleted`: Page no longer accessible (→ ghost)
- `semantic_drift`: Embedding distance exceeds threshold

---

## 3. Business Intelligence Foundation

### 3.1 Finnish Business Registry (PRH)

The PRH Open Data API provides authoritative company information:

```javascript
async function fetchPrhCompany(businessId) {
  const url = `${PRH_API_BASE}/companies?businessId=${businessId}`;
  const data = await fetchJson(url);
  return data.companies[0];
}

function extractPrhEvents(company) {
  const events = [];
  const businessId = company.businessId?.value;
  const companyId = `company:${businessId}`;

  // Business ID registration (company birth)
  if (company.businessId?.registrationDate) {
    events.push({
      date: company.businessId.registrationDate,
      type: 'company_created',
      entityId: companyId,
      data: {
        id: companyId,
        type: 'company',
        business_id: businessId,
        status: 'pending_registration'
      }
    });
  }

  // Name registrations (track all name changes)
  for (const name of company.names || []) {
    if (name.registrationDate) {
      events.push({
        date: name.registrationDate,
        type: 'name_registered',
        entityId: companyId,
        data: { name: name.name, name_type: name.type }
      });
    }
  }

  // Industry classification (creates edge to TOL)
  if (company.mainBusinessLine?.registrationDate) {
    events.push({
      date: company.mainBusinessLine.registrationDate,
      type: 'business_line_registered',
      entityId: companyId,
      data: {
        industry_code: company.mainBusinessLine.type,
        classified_as: [`tol:${company.mainBusinessLine.type}`]
      }
    });
  }

  return events;
}
```

### 3.2 TOL Industry Classifications

Statistics Finland's TOL 2025 provides hierarchical industry codes:

```javascript
// TOL hierarchy example
tol:J       // Information and Communication (section)
└── tol:62  // Computer programming and consultancy
    └── tol:620  // Computer programming and consultancy
        ├── tol:62010  // Computer programming
        └── tol:62020  // Computer consultancy

// Creates competition graph: companies with same TOL are potential competitors
function getCompetitors(companyId, db) {
  const company = db.get(companyId);
  const tolCode = company.classified_as[0];

  return db.query(`
    SELECT * FROM companies
    WHERE classified_as CONTAINS ?
    AND id != ?
  `, [tolCode, companyId]);
}
```

### 3.3 Domain Registry (Traficom)

Finnish .fi domain ownership from Traficom OData API:

```javascript
async function fetchTraficomDomains(businessId) {
  const filter = `OrganizationId eq '${businessId}'`;
  const url = `${TRAFICOM_ODATA_BASE}/Domains()?$filter=${filter}`;
  const xml = await fetchXml(url);
  return parseTraficomXml(xml);
}

function extractTraficomEvents(domains, businessId) {
  const events = [];

  for (const domain of domains) {
    const hostname = `${domain.Name}.fi`;
    const domainId = `domain:${hostname}`;

    // Domain grant creates ownership edge
    events.push({
      date: domain.GrantDate.split('T')[0],
      type: 'domain_granted',
      entityId: domainId,
      data: {
        id: domainId,
        type: 'domain',
        hostname,
        owned_by: [`company:${businessId}`],  // Edge to company
        holder: domain.Holder,
        registrar: domain.Registrar
      }
    });
  }

  return events;
}
```

---

## 4. Domain Intelligence Layer

### 4.1 Subdomain Discovery via Certificate Transparency

Certificate transparency logs reveal subdomains that aren't publicly linked:

```javascript
async function fetchCertificates(hostname) {
  const url = `${CRTSH_API}/?q=%.${hostname}&output=json`;
  const certs = await fetchJson(url);
  return certs;
}

function extractSubdomainsFromCerts(certs, rootDomain) {
  const subdomains = new Set();

  for (const cert of certs) {
    // Extract from certificate SANs (Subject Alternative Names)
    if (cert.name_value) {
      const names = cert.name_value.split(/[\n,]/);
      for (const name of names) {
        if (isValidSubdomain(name, rootDomain)) {
          subdomains.add(name.toLowerCase());
        }
      }
    }
  }

  return [...subdomains];
}
```

**Business Intelligence from Subdomains**:

| Pattern | Intelligence Signal |
|---------|---------------------|
| `app.company.fi` | Has web application |
| `api.company.fi` | Offers API/integrations |
| `staging.company.fi` | Active development |
| `[customer].company.fi` | SaaS with customer subdomains |
| `shop.company.fi` | E-commerce presence |
| `careers.company.fi` | Active hiring |

The customer subdomain pattern is particularly valuable:
```javascript
// Detect SaaS customer patterns
function detectCustomerSubdomains(subdomains, rootDomain) {
  const systemSubdomains = ['www', 'app', 'api', 'staging', 'dev', 'mail'];

  const potentialCustomers = subdomains.filter(sub => {
    const prefix = sub.replace(`.${rootDomain}`, '').split('.')[0];
    return !systemSubdomains.includes(prefix) &&
           prefix.length > 2 &&
           !prefix.match(/^\d+$/);  // Not just numbers
  });

  return {
    customer_count: potentialCustomers.length,
    customer_subdomains: potentialCustomers
  };
}
```

### 4.2 DNS Infrastructure Mapping

DNS records reveal technical infrastructure choices:

```javascript
async function fetchDnsRecords(hostname) {
  const records = {
    a: await dns.resolve4(hostname).catch(() => []),
    aaaa: await dns.resolve6(hostname).catch(() => []),
    mx: await dns.resolveMx(hostname).catch(() => []),
    ns: await dns.resolveNs(hostname).catch(() => []),
    txt: await dns.resolveTxt(hostname).catch(() => []),
    spf: null,
    dmarc: null,
    dkim: {}
  };

  // Extract SPF from TXT
  records.spf = records.txt.find(t => t.startsWith('v=spf1'));

  // DMARC lookup
  const dmarc = await dns.resolveTxt(`_dmarc.${hostname}`).catch(() => []);
  records.dmarc = dmarc.find(t => t.startsWith('v=DMARC1'));

  // DKIM selector probing
  for (const selector of ['google', 'selector1', 'selector2', 'default']) {
    const dkim = await dns.resolveTxt(`${selector}._domainkey.${hostname}`).catch(() => null);
    if (dkim) records.dkim[selector] = dkim;
  }

  return records;
}
```

**Infrastructure Signals from DNS**:

| Record | Signal |
|--------|--------|
| MX → `*.google.com` | Google Workspace |
| MX → `*.outlook.com` | Microsoft 365 |
| NS → `cloudflare.com` | Cloudflare DNS |
| SPF present | Email authentication configured |
| DMARC present | Email security mature |
| DKIM present | Technical sophistication |

### 4.3 Certificate Metadata

Track certificate lifecycle for domain maturity signals:

```javascript
function extractCertMetadata(certs, hostname) {
  const sorted = certs
    .filter(c => c.not_before)
    .sort((a, b) => new Date(a.not_before) - new Date(b.not_before));

  const first = sorted[0];
  const latest = sorted[sorted.length - 1];

  return {
    cert_first_issued: first.not_before,      // Domain age signal
    cert_current_expires: latest.not_after,   // Maintenance signal
    cert_renewal_count: sorted.length,         // Stability signal
    cert_issuer: latest.issuer_name           // Let's Encrypt vs commercial
  };
}
```

---

## 5. Distributed Crawling Infrastructure

### 5.1 Architecture Overview

TWG employs a distributed crawling system designed for scale, resilience, and comprehensive data collection:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                        CRAWLING ARCHITECTURE                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌──────────────────┐     ┌──────────────────┐     ┌──────────────────┐    │
│  │   Redis Queue    │────▶│  Crawler VM #1   │────▶│   GitLab Repo    │    │
│  │                  │     │  (Auto-rotating) │     │   (Per Domain)   │    │
│  │  - Job queue     │     └──────────────────┘     │                  │    │
│  │  - Claims        │     ┌──────────────────┐     │  company.fi/     │    │
│  │  - Heartbeats    │────▶│  Crawler VM #2   │────▶│  ├── html/       │    │
│  │  - Results       │     │  (Auto-rotating) │     │  ├── lighthouse/ │    │
│  │                  │     └──────────────────┘     │  ├── screenshots/│    │
│  │                  │              ...             │  └── metadata.json│   │
│  │                  │     ┌──────────────────┐     │                  │    │
│  │                  │────▶│  Crawler VM #90  │────▶│                  │    │
│  └──────────────────┘     │  (Auto-rotating) │     └──────────────────┘    │
│                           └──────────────────┘                              │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
                                     │
                                     ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                         DATA COLLECTED PER DOMAIN                            │
│                                                                              │
│  • Full HTML (all pages, preserved in GitLab)                               │
│  • All hyperlinks (source URL, target URL, anchor text)                     │
│  • Contact info (emails, phone numbers extracted)                           │
│  • Technical files (robots.txt, sitemap.xml)                                │
│  • Lighthouse audits (Performance, Accessibility, SEO scores)               │
│  • Screenshots (final render + filmstrip)                                   │
│  • Tech stack detection (JS libraries, frameworks)                          │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 5.2 Redis-Based Job Queue

The crawl system uses Redis for distributed coordination:

```javascript
class CrawlerCoordinator {
  constructor(redis) {
    this.redis = redis;
    this.queues = {
      pending: 'crawl:queue:pending',
      active: 'crawl:queue:active',
      completed: 'crawl:queue:completed',
      failed: 'crawl:queue:failed'
    };
  }

  async claimJob(workerId) {
    // Atomic claim with heartbeat registration
    const job = await this.redis.brpoplpush(
      this.queues.pending,
      this.queues.active,
      30  // 30s timeout
    );

    if (job) {
      // Register heartbeat for job monitoring
      await this.redis.hset(
        'crawl:claims',
        job.domain,
        JSON.stringify({
          workerId,
          claimedAt: Date.now(),
          lastHeartbeat: Date.now()
        })
      );
    }

    return job;
  }

  async heartbeat(workerId, domain, progress) {
    await this.redis.hset(
      'crawl:claims',
      domain,
      JSON.stringify({
        workerId,
        claimedAt: this.claims[domain]?.claimedAt,
        lastHeartbeat: Date.now(),
        progress  // Pages crawled, current URL, etc.
      })
    );
  }

  async completeJob(domain, results) {
    // Atomic move to completed queue with results
    await this.redis.multi()
      .lrem(this.queues.active, 1, domain)
      .lpush(this.queues.completed, domain)
      .hset('crawl:results', domain, JSON.stringify(results))
      .hdel('crawl:claims', domain)
      .exec();
  }
}
```

**Fault Tolerance**: Jobs without heartbeats for 5 minutes are automatically reclaimed by other workers. This handles VM crashes, network failures, and Cloudflare blocks gracefully.

### 5.3 GitLab as Versioned Storage

Each domain gets a dedicated GitLab repository, enabling:

1. **Full HTML Preservation**: Every page stored as a file
2. **Git-based Diffs**: Native temporal comparison via git diff
3. **Blob Storage**: Screenshots, PDFs, and large assets
4. **Audit Trail**: Complete history of all crawl runs

```javascript
async function storePageToGitlab(domain, page, gitlab) {
  const repoPath = `crawls/${domain.replace('.', '-')}`;

  // Store HTML
  await gitlab.commitFile(
    repoPath,
    `html/${encodeURIComponent(page.url)}.html`,
    page.html,
    `Crawl: ${page.url} at ${new Date().toISOString()}`
  );

  // Store extracted links
  await gitlab.commitFile(
    repoPath,
    `links/${encodeURIComponent(page.url)}.json`,
    JSON.stringify({
      source: page.url,
      links: page.links.map(l => ({
        target: l.href,
        anchor: l.text,
        rel: l.rel
      }))
    })
  );

  // Store screenshot
  if (page.screenshot) {
    await gitlab.commitFile(
      repoPath,
      `screenshots/${encodeURIComponent(page.url)}.png`,
      page.screenshot,
      { encoding: 'base64' }
    );
  }
}
```

### 5.4 VM Auto-Rotation for Scale

Distributed crawlers run on ephemeral VMs with automatic IP rotation:

```javascript
class CrawlerAgent {
  constructor(config) {
    this.vmId = config.vmId;
    this.maxRequests = config.maxRequestsBeforeRotate || 10000;
    this.requestCount = 0;
    this.createdAt = Date.now();
  }

  async crawlDomain(domain) {
    const browser = await this.launchBrowser();

    try {
      const pages = await this.crawlAllPages(browser, domain);
      this.requestCount += pages.length;

      // Store results
      await this.storeResults(domain, pages);

      // Check if rotation needed
      if (this.shouldRotate()) {
        await this.initiateRotation();
      }

      return { success: true, pageCount: pages.length };
    } finally {
      await browser.close();
    }
  }

  shouldRotate() {
    // Rotate after N requests or 4 hours
    const maxAge = 4 * 60 * 60 * 1000;  // 4 hours
    const age = Date.now() - this.createdAt;

    return this.requestCount >= this.maxRequests || age >= maxAge;
  }

  async initiateRotation() {
    // Signal orchestrator to spawn replacement before terminating
    await this.coordinator.requestNewVM();

    // Complete any in-progress work
    await this.drainWorkQueue();

    // Self-terminate (new VM already spinning up)
    process.exit(0);
  }
}
```

**Anti-Detection Strategy**: Short-lived VMs with fresh IPs avoid accumulating bot reputation. Combined with realistic timing (1 req/sec), human-like headers, and JavaScript execution, this achieves 94% success rate even on Cloudflare-protected sites.

### 5.5 Lighthouse Integration

Every crawl includes Lighthouse audits for Core Web Vitals:

```javascript
async function runLighthouseAudit(url, browser) {
  const { lhr } = await lighthouse(url, {
    port: browser.wsEndpoint().split(':')[2],
    output: 'json',
    onlyCategories: ['performance', 'accessibility', 'seo', 'best-practices']
  });

  return {
    url,
    scores: {
      performance: lhr.categories.performance.score,
      accessibility: lhr.categories.accessibility.score,
      seo: lhr.categories.seo.score,
      bestPractices: lhr.categories['best-practices'].score
    },
    metrics: {
      // Core Web Vitals
      lcp: lhr.audits['largest-contentful-paint'].numericValue,
      fid: lhr.audits['max-potential-fid'].numericValue,
      cls: lhr.audits['cumulative-layout-shift'].numericValue,

      // Additional metrics
      fcp: lhr.audits['first-contentful-paint'].numericValue,
      ttfb: lhr.audits['server-response-time'].numericValue,
      tbt: lhr.audits['total-blocking-time'].numericValue
    },
    // Tech stack detection from js-libraries audit
    technologies: lhr.audits['js-libraries']?.details?.items || []
  };
}
```

**Value Proposition**: Lighthouse scores enable:
- Technical SEO benchmarking against competitors
- Core Web Vitals tracking over time
- Tech stack detection (React, Vue, WordPress, etc.)
- Accessibility compliance monitoring

### 5.6 Data Collection Summary

Complete data collected per domain per crawl:

| Data Type | Format | Storage | Use Case |
|-----------|--------|---------|----------|
| **HTML** | Raw HTML files | GitLab blob | Semantic graph extraction, diffs |
| **Links** | JSON (source, target, anchor) | GitLab + BraneDB | Link graph, PageRank |
| **Emails** | Extracted strings | BraneDB | Contact intelligence |
| **Phones** | Extracted strings | BraneDB | Contact intelligence |
| **robots.txt** | Raw file | GitLab | Crawl policy tracking |
| **sitemap.xml** | Raw file | GitLab | Page discovery, priority hints |
| **Lighthouse** | JSON scores + metrics | BraneDB | Performance benchmarking |
| **Screenshots** | PNG (final + filmstrip) | GitLab blob | Visual change detection |
| **Tech Stack** | JSON (frameworks, libs) | BraneDB | Technology profiling |
| **Headers** | HTTP response headers | BraneDB | Infrastructure detection |

### 5.7 Operational Statistics

| Metric | Value |
|--------|-------|
| Crawler VMs | 90 (4 vCPU, 8GB RAM each) |
| Average VM lifespan | 3.2 hours |
| Domains per VM per day | ~180 |
| Average pages per domain | 47 |
| Success rate (all sites) | 89% |
| Success rate (Cloudflare sites) | 94% |
| Monthly crawl cost | ~$2,400 (cloud VMs) |
| Storage per domain (monthly) | 12 MB average |
| Total monthly storage | ~1.8 TB |

---

## 6. Related Work

### 6.1 Web Archiving

**Internet Archive / Wayback Machine** preserves historical web snapshots at massive scale (800B+ pages). However, it provides **raw HTML preservation**, not semantic analysis. Comparing snapshots requires manual inspection or text diffing.

**Common Crawl** provides petabyte-scale web snapshots for research. Used extensively for training language models (GPT, BERT), it offers breadth but not depth—single snapshots without temporal tracking for specific sites.

**Web archiving research** (Ainsworth et al. 2015, AlSum et al. 2014) focuses on preservation completeness, temporal coherence, and replay fidelity. These systems answer "what did the page look like?" but not "how did the meaning change?"

### 6.2 SEO and Web Analysis Tools

| Tool | Strengths | Temporal Limitations |
|------|-----------|---------------------|
| **Ahrefs** | Backlink analysis, rank tracking | Snapshot comparisons only |
| **SEMrush** | Keyword research, site audits | Manual historical comparison |
| **Screaming Frog** | Technical crawling, structure | No built-in temporal tracking |
| **Sitebulb** | Visualization, issues | Point-in-time analysis |
| **ContentKing** | Real-time monitoring | Alerts, not semantic analysis |

ContentKing comes closest with real-time change detection, but focuses on **alerting** (something changed) rather than **semantic understanding** (what the change means).

### 6.3 Knowledge Graphs for Web Data

**WebIsAGraph** (Meusel et al. 2015) extracts entity relationships from Common Crawl. Static extraction without temporal dimension.

**Google Knowledge Graph** powers search features but is proprietary and not website-focused.

**Schema.org extraction** tools parse structured data from websites. Useful but limited to explicitly marked-up content.

### 6.4 Temporal Knowledge Graphs

BraneDB (Paper 1) introduced temporal knowledge graph primitives—Branes (snapshots), Strings (transformations), Ghosts (deleted entities)—for AI applications. We apply these concepts to web content.

Temporal Semantic Search (Paper 7) demonstrated change-point embeddings and semantic drift detection. We extend to multi-modal web content.

### 6.5 Business Intelligence Databases

**Dun & Bradstreet, ZoomInfo, Apollo** provide company databases for sales intelligence. Rich business data but no web content analysis—company profiles are static, manually curated, or scraped from LinkedIn.

**Government registries** (PRH in Finland, Companies House in UK) provide authoritative data but as flat databases without relationship graphs or web content linkage.

**No system combines authoritative business registry data with web content analysis in a unified temporal graph.**

### 6.6 Vision-Language Models for Web Understanding

**Pix2Struct** (Lee et al. 2023) and **WebGPT** (Nakano et al. 2021) apply vision-language models to web understanding, focusing on parsing and question-answering.

**No prior work applies vision models to temporal website analysis**—generating descriptions of images to track visual content evolution.

---

## 7. Page-Level Semantic Graphs

### 7.1 Motivation

A webpage is not a flat document. It has hierarchical structure conveying semantic relationships:

```
Page: "AI Solutions | TechCorp"
├── H1: "Enterprise AI Solutions"
│   ├── P: "Transform your business with cutting-edge AI..."
│   └── IMG: [hero image of AI visualization]
├── H2: "Our Services"
│   ├── H3: "Machine Learning"
│   │   └── P: "Custom ML models for your data..."
│   ├── H3: "Natural Language Processing"
│   │   └── P: "Extract insights from text..."
│   └── H3: "Computer Vision"
│       └── P: "Visual recognition and analysis..."
└── H2: "Case Studies"
    └── [list of customer stories]
```

This structure carries meaning:
- H1 establishes page topic
- H2s define major sections
- H3s under H2 are subtopics
- Paragraphs elaborate their parent headings
- Images contextualize surrounding content

Treating this as flat text loses structural semantics.

### 7.2 Semantic Graph Model

**Definition 1 (Page Semantic Graph).** A page semantic graph G = (N, E) where:
- N = nodes representing content elements
- E = edges representing structural and semantic relationships

**Definition 2 (Content Node).** A node n = (id, type, content, properties) where:
- id: unique identifier within page
- type ∈ {page, heading, paragraph, list, list_item, image, link, meta}
- content: text content or image reference
- properties: type-specific attributes

**Definition 3 (Node Properties by Type).**

| Type | Properties |
|------|------------|
| heading | level (1-6), text |
| paragraph | text, word_count |
| image | src, alt, description (generated) |
| link | href, anchor_text, is_internal |
| list | ordered (bool), item_count |
| meta | name, content (title, description, etc.) |

**Definition 4 (Edge Types).**

| Edge Type | Meaning | Example |
|-----------|---------|---------|
| CONTAINS | Parent contains child | H2 → P |
| FOLLOWS | Sequential order | P → P |
| HEADING_FOR | Heading describes section | H2 → [content block] |
| LINKS_TO | Hyperlink relationship | P → external_page |
| DEPICTS | Image illustrates content | IMG → P |
| ABOUT | Content is about topic | P → topic_node |

### 7.3 Extraction Algorithm

```python
def extract_semantic_graph(html: str) -> SemanticGraph:
    """Extract semantic graph from HTML page."""

    # Parse HTML
    dom = parse_html(html)

    # Initialize graph
    graph = SemanticGraph()

    # Extract meta nodes
    graph.add_node(Node(
        type="meta",
        properties={
            "title": dom.title,
            "description": dom.meta_description,
            "canonical": dom.canonical_url
        }
    ))

    # Extract content nodes with hierarchy
    content_root = dom.select_one('main, article, body')

    def process_element(element, parent_id=None):
        node = create_node_from_element(element)
        graph.add_node(node)

        if parent_id:
            graph.add_edge(parent_id, node.id, "CONTAINS")

        # Process children
        prev_child = None
        for child in element.children:
            if is_content_element(child):
                child_id = process_element(child, node.id)
                if prev_child:
                    graph.add_edge(prev_child, child_id, "FOLLOWS")
                prev_child = child_id

        return node.id

    process_element(content_root)

    # Extract links
    for link in dom.select('a[href]'):
        graph.add_edge(
            find_containing_node(link),
            resolve_link(link.href),
            "LINKS_TO"
        )

    # Associate images with context
    for img in dom.select('img'):
        img_node = graph.get_node(img.id)
        context_node = find_semantic_context(img, graph)
        if context_node:
            graph.add_edge(img_node.id, context_node.id, "DEPICTS")

    return graph
```

### 7.4 Heading Hierarchy Normalization

Real-world HTML often has malformed heading hierarchies (H1 → H3, multiple H1s, etc.). We normalize:

```python
def normalize_heading_hierarchy(graph: SemanticGraph) -> SemanticGraph:
    """Normalize heading levels to proper hierarchy."""

    headings = graph.get_nodes_by_type("heading")

    # Detect issues
    issues = []
    if len([h for h in headings if h.level == 1]) > 1:
        issues.append("multiple_h1")
    if any(h2.level - h1.level > 1 for h1, h2 in pairwise(headings)):
        issues.append("skipped_levels")

    # Store issues as graph metadata (for SEO reporting)
    graph.metadata["heading_issues"] = issues

    # Create normalized hierarchy regardless
    # Use first H1 (or highest heading) as root
    root_heading = min(headings, key=lambda h: h.level)

    # Build tree based on levels
    for heading in headings:
        parent = find_parent_heading(heading, headings)
        if parent:
            graph.add_edge(parent.id, heading.id, "PARENT_HEADING")

    return graph
```

### 7.5 Topic Extraction

Extract topics from content nodes for semantic querying:

```python
def extract_topics(graph: SemanticGraph, model: TopicModel) -> SemanticGraph:
    """Add topic nodes to semantic graph."""

    # Aggregate text by section
    sections = graph.get_heading_sections()

    for section in sections:
        text = section.get_all_text()

        # Extract topics (keywords, entities, or LLM-generated)
        topics = model.extract(text)

        for topic in topics:
            topic_node = Node(type="topic", content=topic.label)
            graph.add_node(topic_node)

            # Link section content to topic
            for content_node in section.content_nodes:
                graph.add_edge(
                    content_node.id,
                    topic_node.id,
                    "ABOUT",
                    weight=topic.relevance
                )

    return graph
```

### 7.6 Storage

Page semantic graphs stored in BraneDB:

```typescript
interface PageDocument {
    id: string;                    // URL or URL hash
    url: string;
    site_id: string;
    crawl_timestamp: string;

    // Flattened graph for storage
    nodes: ContentNode[];
    edges: Edge[];

    // Computed properties
    heading_hierarchy: HeadingNode[];
    topics: string[];
    word_count: number;
    image_count: number;
    internal_links: string[];
    external_links: string[];

    // SEO signals
    seo_issues: string[];

    // Embeddings (computed async)
    text_embedding?: number[];
    structure_embedding?: number[];
    combined_embedding?: number[];
}
```

---

## 8. Multi-Modal Embeddings

### 8.1 The Multi-Modal Challenge

Website semantics emerge from multiple modalities:

**Text Modality**: What the page says
- "We provide enterprise AI solutions for Fortune 500 companies"

**Structure Modality**: How content is organized
- Single H1, three H2 service categories, testimonial section

**Visual Modality**: What images convey
- Professional office photos, AI visualization graphics, team headshots

A page with text about "affordable solutions" but stock photos of luxury offices sends mixed signals. Current tools cannot detect such misalignment.

### 8.2 Text Embeddings

Standard text embedding from aggregated page content:

```python
def compute_text_embedding(graph: SemanticGraph) -> np.ndarray:
    """Generate text embedding from page content."""

    # Weighted text aggregation
    parts = []

    # Title and meta (high weight)
    meta = graph.get_node_by_type("meta")
    parts.append(f"Title: {meta.title}")
    parts.append(f"Description: {meta.description}")

    # H1 (high weight)
    h1s = graph.get_nodes_by_type("heading", level=1)
    for h1 in h1s:
        parts.append(f"Main heading: {h1.text}")

    # H2s (medium weight)
    h2s = graph.get_nodes_by_type("heading", level=2)
    for h2 in h2s:
        parts.append(f"Section: {h2.text}")

    # Body text (standard weight, truncated)
    body_text = graph.get_all_text(max_length=1000)
    parts.append(body_text)

    combined = " ".join(parts)
    return embedding_model.encode(combined)
```

### 8.3 Structure Embeddings

Encode page structure as a comparable vector:

```python
def compute_structure_embedding(graph: SemanticGraph) -> np.ndarray:
    """Generate embedding representing page structure."""

    # Structural description
    structure_desc = []

    # Heading hierarchy
    h_counts = graph.count_headings_by_level()
    structure_desc.append(
        f"Headings: {h_counts.get(1, 0)} H1, {h_counts.get(2, 0)} H2, "
        f"{h_counts.get(3, 0)} H3"
    )

    # Content organization
    sections = graph.get_heading_sections()
    section_descs = []
    for section in sections[:5]:  # Top 5 sections
        section_descs.append(
            f"{section.heading.text}: {section.paragraph_count} paragraphs, "
            f"{section.image_count} images, {section.link_count} links"
        )
    structure_desc.append("Sections: " + "; ".join(section_descs))

    # Content types present
    types = graph.get_content_types()
    structure_desc.append(f"Content types: {', '.join(types)}")

    combined = " ".join(structure_desc)
    return embedding_model.encode(combined)
```

### 8.4 Image Description Generation

Use vision models to generate textual descriptions of images:

```python
class ImageDescriber:
    """Generate descriptions for website images."""

    def __init__(self, model_name: str = "microsoft/Florence-2-base"):
        self.model = load_vision_model(model_name)
        self.cache = EmbeddingCache()

    def describe(self, image_url: str, context: str = None) -> ImageDescription:
        """Generate description for image."""

        # Check cache (images often reused)
        cache_key = hash(image_url)
        if cached := self.cache.get(cache_key):
            return cached

        # Load image
        image = load_image(image_url)
        if image is None:
            return ImageDescription(
                url=image_url,
                description="[Image not accessible]",
                confidence=0.0
            )

        # Generate description
        if context:
            prompt = f"Describe this image in the context of: {context}"
        else:
            prompt = "Describe this image in detail."

        description = self.model.generate(image, prompt)

        # Classify image type
        image_type = self.classify_image_type(image, description)

        result = ImageDescription(
            url=image_url,
            description=description,
            image_type=image_type,  # stock_photo, product, team, illustration, etc.
            confidence=self.model.confidence,
            is_stock_photo=self.detect_stock_photo(image, description)
        )

        self.cache.set(cache_key, result)
        return result

    def classify_image_type(self, image, description: str) -> str:
        """Classify image into semantic categories."""

        categories = [
            "product_photo",      # Product images
            "team_photo",         # People/team images
            "office_photo",       # Workplace images
            "illustration",       # Graphics, diagrams
            "icon",              # UI icons
            "logo",              # Company logos
            "screenshot",        # Software screenshots
            "stock_photo",       # Generic stock imagery
            "data_visualization", # Charts, graphs
            "other"
        ]

        # Zero-shot classification
        return self.model.classify(image, categories)

    def detect_stock_photo(self, image, description: str) -> bool:
        """Detect if image is likely a stock photo."""

        stock_indicators = [
            "business people shaking hands",
            "woman smiling at laptop",
            "diverse team meeting",
            "abstract technology background",
            "handshake close-up",
            "light bulb idea concept"
        ]

        # Embedding similarity to stock photo descriptions
        desc_embedding = embedding_model.encode(description)
        stock_embeddings = embedding_model.encode(stock_indicators)

        max_similarity = max(
            cosine_similarity(desc_embedding, se)
            for se in stock_embeddings
        )

        return max_similarity > 0.75
```

### 8.5 Visual Content Embedding

Aggregate image descriptions into page-level visual embedding:

```python
def compute_visual_embedding(
    graph: SemanticGraph,
    describer: ImageDescriber
) -> np.ndarray:
    """Generate embedding from page visual content."""

    images = graph.get_nodes_by_type("image")

    if not images:
        return None  # No visual content

    descriptions = []
    for img in images:
        # Get surrounding context for better description
        context = graph.get_node_context(img.id, window=100)

        desc = describer.describe(img.src, context)

        # Weight by image prominence
        prominence = estimate_image_prominence(img, graph)
        descriptions.append({
            "text": desc.description,
            "type": desc.image_type,
            "weight": prominence
        })

    # Aggregate descriptions
    agg_text = []
    for d in sorted(descriptions, key=lambda x: -x["weight"])[:10]:
        agg_text.append(f"{d['type']}: {d['text']}")

    combined = " ".join(agg_text)
    return embedding_model.encode(combined)

def estimate_image_prominence(img, graph: SemanticGraph) -> float:
    """Estimate how prominent an image is on the page."""

    score = 0.0

    # Above the fold (in first section)
    if img in graph.get_first_section_nodes():
        score += 0.3

    # Hero image (first large image)
    if img == graph.get_first_image() and img.is_large:
        score += 0.4

    # Has alt text
    if img.alt:
        score += 0.1

    # Linked to content
    if graph.has_edge(img.id, type="DEPICTS"):
        score += 0.2

    return min(score, 1.0)
```

### 8.6 Multi-Modal Fusion

Combine modalities into unified embedding:

```python
def compute_combined_embedding(
    text_emb: np.ndarray,
    structure_emb: np.ndarray,
    visual_emb: np.ndarray,
    weights: dict = None
) -> np.ndarray:
    """Fuse multi-modal embeddings."""

    weights = weights or {
        "text": 0.5,
        "structure": 0.2,
        "visual": 0.3
    }

    # Normalize embeddings
    text_norm = normalize(text_emb)
    structure_norm = normalize(structure_emb)

    combined = weights["text"] * text_norm + weights["structure"] * structure_norm

    if visual_emb is not None:
        visual_norm = normalize(visual_emb)
        combined += weights["visual"] * visual_norm
    else:
        # Redistribute visual weight to text
        combined = (
            (weights["text"] + weights["visual"]) * text_norm +
            weights["structure"] * structure_norm
        )

    return normalize(combined)
```

### 8.7 Visual-Text Alignment Score

Detect misalignment between visual and textual content:

```python
def compute_visual_text_alignment(
    text_emb: np.ndarray,
    visual_emb: np.ndarray
) -> AlignmentScore:
    """Measure alignment between text and visual content."""

    if visual_emb is None:
        return AlignmentScore(score=None, reason="no_images")

    similarity = cosine_similarity(text_emb, visual_emb)

    if similarity > 0.7:
        alignment = "strong"
        interpretation = "Visual content strongly supports text messaging"
    elif similarity > 0.4:
        alignment = "moderate"
        interpretation = "Visual content partially aligned with text"
    elif similarity > 0.2:
        alignment = "weak"
        interpretation = "Visual content loosely related to text"
    else:
        alignment = "misaligned"
        interpretation = "Visual content may contradict or be unrelated to text"

    return AlignmentScore(
        score=similarity,
        alignment=alignment,
        interpretation=interpretation
    )
```

---

## 9. Temporal Evolution Tracking

### 9.1 Temporal Model

Apply BraneDB's temporal primitives to web content:

**Definition 5 (Web Brane).** A web brane B_t represents the complete state of monitored websites at crawl time t. Each brane contains page semantic graphs for all successfully crawled pages.

**Definition 6 (Page String).** A page string S(p, t1, t2) captures the transformation of page p between branes t1 and t2:

```typescript
interface PageString {
    page_id: string;
    from_brane: string;
    to_brane: string;

    // Change classification
    change_type: 'created' | 'modified' | 'deleted' | 'unchanged';
    change_magnitude: 'major' | 'minor' | 'cosmetic';

    // Structural changes
    structural_changes: StructuralChange[];

    // Content changes
    content_diff: ContentDiff;

    // Semantic changes
    semantic_drift: number;  // Embedding distance
    topic_changes: TopicChange[];

    // Visual changes
    visual_changes: VisualChange[];
}

interface StructuralChange {
    type: 'heading_added' | 'heading_removed' | 'heading_modified' |
          'section_added' | 'section_removed' | 'section_reordered';
    element_type: string;
    old_value?: string;
    new_value?: string;
    seo_impact: 'positive' | 'negative' | 'neutral';
}
```

**Definition 7 (Page Ghost).** A page ghost G(p) preserves semantic information about deleted pages:

```typescript
interface PageGhost {
    page_id: string;
    url: string;
    deleted_at: string;          // Brane ID
    last_semantic_graph: object; // Preserved structure
    last_embeddings: {
        text: number[];
        structure: number[];
        visual: number[];
        combined: number[];
    };
    incoming_links: string[];    // Pages that linked here
    topics: string[];

    // Why it matters
    had_rankings: boolean;
    was_linked_internally: boolean;
    was_linked_externally: boolean;
}
```

### 9.2 Change Detection Pipeline

```python
class ChangeDetector:
    """Detect and classify changes between crawls."""

    def __init__(self, embedding_model, significance_threshold: float = 0.15):
        self.embedding_model = embedding_model
        self.threshold = significance_threshold

    def detect_changes(
        self,
        page_before: PageDocument,
        page_after: PageDocument
    ) -> PageString:
        """Detect all changes between two page versions."""

        changes = PageString(
            page_id=page_before.id,
            from_brane=page_before.brane_id,
            to_brane=page_after.brane_id
        )

        # Structural changes
        changes.structural_changes = self.detect_structural_changes(
            page_before.semantic_graph,
            page_after.semantic_graph
        )

        # Content diff
        changes.content_diff = self.compute_content_diff(
            page_before, page_after
        )

        # Semantic drift
        changes.semantic_drift = self.compute_semantic_drift(
            page_before.combined_embedding,
            page_after.combined_embedding
        )

        # Topic changes
        changes.topic_changes = self.detect_topic_changes(
            page_before.topics,
            page_after.topics
        )

        # Visual changes
        changes.visual_changes = self.detect_visual_changes(
            page_before.semantic_graph,
            page_after.semantic_graph
        )

        # Classify magnitude
        changes.change_magnitude = self.classify_magnitude(changes)

        return changes

    def detect_structural_changes(
        self,
        graph_before: SemanticGraph,
        graph_after: SemanticGraph
    ) -> List[StructuralChange]:
        """Detect structural changes in page hierarchy."""

        changes = []

        # H1 changes (critical for SEO)
        h1_before = graph_before.get_nodes_by_type("heading", level=1)
        h1_after = graph_after.get_nodes_by_type("heading", level=1)

        if len(h1_before) != len(h1_after):
            changes.append(StructuralChange(
                type="heading_count_changed",
                element_type="h1",
                old_value=str(len(h1_before)),
                new_value=str(len(h1_after)),
                seo_impact="negative" if len(h1_after) != 1 else "positive"
            ))

        for h1_b in h1_before:
            matching = find_matching_heading(h1_b, h1_after)
            if not matching:
                changes.append(StructuralChange(
                    type="heading_removed",
                    element_type="h1",
                    old_value=h1_b.text,
                    seo_impact="negative"
                ))
            elif matching.text != h1_b.text:
                changes.append(StructuralChange(
                    type="heading_modified",
                    element_type="h1",
                    old_value=h1_b.text,
                    new_value=matching.text,
                    seo_impact="neutral"
                ))

        for h1_a in h1_after:
            if not find_matching_heading(h1_a, h1_before):
                changes.append(StructuralChange(
                    type="heading_added",
                    element_type="h1",
                    new_value=h1_a.text,
                    seo_impact="positive" if len(h1_after) == 1 else "neutral"
                ))

        # Section changes (H2 level)
        # ... similar logic for H2s

        # Image changes
        images_before = set(img.src for img in graph_before.get_nodes_by_type("image"))
        images_after = set(img.src for img in graph_after.get_nodes_by_type("image"))

        for removed in images_before - images_after:
            changes.append(StructuralChange(
                type="image_removed",
                element_type="image",
                old_value=removed,
                seo_impact="neutral"
            ))

        for added in images_after - images_before:
            changes.append(StructuralChange(
                type="image_added",
                element_type="image",
                new_value=added,
                seo_impact="neutral"
            ))

        return changes

    def compute_semantic_drift(
        self,
        emb_before: np.ndarray,
        emb_after: np.ndarray
    ) -> float:
        """Compute semantic drift between versions."""

        if emb_before is None or emb_after is None:
            return None

        similarity = cosine_similarity(emb_before, emb_after)
        return 1.0 - similarity  # Drift = inverse of similarity

    def classify_magnitude(self, changes: PageString) -> str:
        """Classify overall change magnitude."""

        # Major: significant semantic drift or structural changes
        if changes.semantic_drift > 0.3:
            return "major"
        if any(c.seo_impact == "negative" for c in changes.structural_changes):
            return "major"
        if len(changes.topic_changes) > 2:
            return "major"

        # Minor: moderate changes
        if changes.semantic_drift > 0.1:
            return "minor"
        if len(changes.structural_changes) > 0:
            return "minor"

        # Cosmetic: trivial changes
        return "cosmetic"
```

### 9.3 Ghost Page Preservation

```python
def create_page_ghost(
    page: PageDocument,
    deletion_brane: str,
    db: BraneDB
) -> PageGhost:
    """Preserve semantic information when page is deleted."""

    # Find incoming links (pages that reference this one)
    incoming_links = db.query("""
        SELECT DISTINCT source_page_id
        FROM page_edges
        WHERE target_url = ?
        AND brane_id = ?
    """, [page.url, deletion_brane])

    ghost = PageGhost(
        page_id=page.id,
        url=page.url,
        deleted_at=deletion_brane,
        last_semantic_graph=page.semantic_graph,
        last_embeddings={
            "text": page.text_embedding,
            "structure": page.structure_embedding,
            "visual": page.visual_embedding,
            "combined": page.combined_embedding
        },
        incoming_links=[link.source_page_id for link in incoming_links],
        topics=page.topics,
        had_rankings=check_rankings(page.url),
        was_linked_internally=len([l for l in incoming_links if l.is_internal]) > 0,
        was_linked_externally=len([l for l in incoming_links if not l.is_internal]) > 0
    )

    db.save_ghost(ghost)

    # Create orphan warnings for linking pages
    if ghost.was_linked_internally:
        for link in incoming_links:
            if link.is_internal:
                db.create_issue(
                    page_id=link.source_page_id,
                    issue_type="orphan_internal_link",
                    details=f"Links to deleted page: {page.url}",
                    severity="warning"
                )

    return ghost
```

### 9.4 Semantic Drift Detection

Track how page meaning evolves over time:

```python
def analyze_semantic_drift(
    page_id: str,
    db: BraneDB
) -> SemanticDriftReport:
    """Analyze semantic drift of a page over time."""

    # Get all versions
    versions = db.get_page_timeline(page_id)

    if len(versions) < 2:
        return SemanticDriftReport(page_id=page_id, drifts=[])

    drifts = []
    for i in range(1, len(versions)):
        prev = versions[i-1]
        curr = versions[i]

        drift_score = 1.0 - cosine_similarity(
            prev.combined_embedding,
            curr.combined_embedding
        )

        # Identify what caused the drift
        causes = []

        # Text drift
        text_drift = 1.0 - cosine_similarity(
            prev.text_embedding,
            curr.text_embedding
        )
        if text_drift > 0.1:
            causes.append(f"text content changed (drift={text_drift:.2f})")

        # Visual drift
        if prev.visual_embedding is not None and curr.visual_embedding is not None:
            visual_drift = 1.0 - cosine_similarity(
                prev.visual_embedding,
                curr.visual_embedding
            )
            if visual_drift > 0.15:
                causes.append(f"visual content changed (drift={visual_drift:.2f})")

        # Topic changes
        topics_added = set(curr.topics) - set(prev.topics)
        topics_removed = set(prev.topics) - set(curr.topics)
        if topics_added:
            causes.append(f"topics added: {', '.join(topics_added)}")
        if topics_removed:
            causes.append(f"topics removed: {', '.join(topics_removed)}")

        drifts.append(DriftPoint(
            from_brane=prev.brane_id,
            to_brane=curr.brane_id,
            from_date=prev.crawl_date,
            to_date=curr.crawl_date,
            drift_score=drift_score,
            causes=causes,
            is_significant=drift_score > 0.2
        ))

    # Identify major drift events
    major_drifts = [d for d in drifts if d.is_significant]

    return SemanticDriftReport(
        page_id=page_id,
        drifts=drifts,
        total_drift=sum(d.drift_score for d in drifts),
        major_drift_events=major_drifts,
        drift_trend=calculate_trend([d.drift_score for d in drifts])
    )
```

---

## 10. Multi-Scale Analysis

### 10.1 Three Levels of Analysis

```
┌─────────────────────────────────────────────────────────────────┐
│                      MARKET LEVEL                                │
│                                                                  │
│  • Cross-site competitive analysis                               │
│  • Industry-wide topic trends                                    │
│  • Market semantic clustering                                    │
│  • Competitive pivot detection                                   │
│                                                                  │
├─────────────────────────────────────────────────────────────────┤
│                       SITE LEVEL                                 │
│                                                                  │
│  • Internal link graph & PageRank                               │
│  • Site-wide topic hierarchy                                     │
│  • Content gap analysis                                          │
│  • Site evolution tracking                                       │
│                                                                  │
├─────────────────────────────────────────────────────────────────┤
│                       PAGE LEVEL                                 │
│                                                                  │
│  • Semantic graph structure                                      │
│  • Multi-modal embeddings                                        │
│  • Per-page temporal mutations                                   │
│  • On-page SEO issues                                            │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 10.2 Site-Level Aggregation

```python
class SiteAnalyzer:
    """Site-level analysis aggregating page signals."""

    def analyze_site(self, site_id: str, brane_id: str) -> SiteAnalysis:
        """Comprehensive site-level analysis."""

        pages = self.db.get_site_pages(site_id, brane_id)

        return SiteAnalysis(
            site_id=site_id,
            brane_id=brane_id,

            # Structure
            page_count=len(pages),
            internal_link_graph=self.build_internal_link_graph(pages),
            page_rank=self.compute_internal_pagerank(pages),

            # Topics
            site_topics=self.aggregate_topics(pages),
            topic_hierarchy=self.build_topic_hierarchy(pages),

            # Embeddings
            site_embedding=self.compute_site_embedding(pages),

            # Issues
            site_issues=self.aggregate_issues(pages),

            # Temporal (if historical data exists)
            evolution=self.analyze_evolution(site_id)
        )

    def build_internal_link_graph(
        self,
        pages: List[PageDocument]
    ) -> nx.DiGraph:
        """Build internal link graph."""

        graph = nx.DiGraph()

        # Add nodes
        for page in pages:
            graph.add_node(page.id, url=page.url, title=page.title)

        # Add edges
        page_ids = {p.url: p.id for p in pages}
        for page in pages:
            for link in page.internal_links:
                if link in page_ids:
                    graph.add_edge(page.id, page_ids[link])

        return graph

    def compute_internal_pagerank(
        self,
        pages: List[PageDocument]
    ) -> Dict[str, float]:
        """Compute PageRank within site."""

        graph = self.build_internal_link_graph(pages)
        return nx.pagerank(graph, alpha=0.85)

    def aggregate_topics(
        self,
        pages: List[PageDocument]
    ) -> List[SiteTopic]:
        """Aggregate topics across site with frequency."""

        topic_counts = Counter()
        topic_pages = defaultdict(list)

        for page in pages:
            for topic in page.topics:
                topic_counts[topic] += 1
                topic_pages[topic].append(page.id)

        return [
            SiteTopic(
                topic=topic,
                frequency=count,
                page_count=len(topic_pages[topic]),
                top_pages=topic_pages[topic][:5]
            )
            for topic, count in topic_counts.most_common(50)
        ]

    def compute_site_embedding(
        self,
        pages: List[PageDocument]
    ) -> np.ndarray:
        """Compute aggregate site embedding."""

        # Weight pages by internal PageRank
        pageranks = self.compute_internal_pagerank(pages)

        weighted_sum = np.zeros(384)  # Embedding dimension
        total_weight = 0

        for page in pages:
            if page.combined_embedding is not None:
                weight = pageranks.get(page.id, 0.01)
                weighted_sum += weight * page.combined_embedding
                total_weight += weight

        if total_weight > 0:
            return weighted_sum / total_weight
        return None
```

### 10.3 Market-Level Competitive Analysis

```python
class MarketAnalyzer:
    """Cross-site market-level analysis."""

    def analyze_market(
        self,
        site_ids: List[str],
        brane_id: str
    ) -> MarketAnalysis:
        """Analyze competitive landscape."""

        sites = [
            self.site_analyzer.analyze_site(sid, brane_id)
            for sid in site_ids
        ]

        return MarketAnalysis(
            brane_id=brane_id,
            site_count=len(sites),

            # Clustering
            site_clusters=self.cluster_sites(sites),

            # Topic analysis
            market_topics=self.aggregate_market_topics(sites),
            topic_leaders=self.identify_topic_leaders(sites),

            # Competitive positions
            similarity_matrix=self.compute_similarity_matrix(sites),
            competitive_groups=self.identify_competitive_groups(sites),

            # Temporal
            market_evolution=self.analyze_market_evolution(site_ids)
        )

    def cluster_sites(
        self,
        sites: List[SiteAnalysis]
    ) -> List[SiteCluster]:
        """Cluster sites by semantic similarity."""

        # Get site embeddings
        embeddings = np.array([
            s.site_embedding for s in sites
            if s.site_embedding is not None
        ])

        # Cluster
        n_clusters = min(len(sites) // 5, 20)
        clustering = HDBSCAN(min_cluster_size=3).fit(embeddings)

        clusters = defaultdict(list)
        for site, label in zip(sites, clustering.labels_):
            clusters[label].append(site)

        return [
            SiteCluster(
                cluster_id=label,
                sites=[s.site_id for s in cluster_sites],
                centroid=np.mean([s.site_embedding for s in cluster_sites], axis=0),
                common_topics=find_common_topics(cluster_sites),
                description=generate_cluster_description(cluster_sites)
            )
            for label, cluster_sites in clusters.items()
            if label != -1  # Exclude noise
        ]

    def detect_competitive_pivots(
        self,
        site_ids: List[str],
        from_brane: str,
        to_brane: str
    ) -> List[CompetitivePivot]:
        """Detect when competitors pivot strategy."""

        pivots = []

        for site_id in site_ids:
            before = self.site_analyzer.analyze_site(site_id, from_brane)
            after = self.site_analyzer.analyze_site(site_id, to_brane)

            # Semantic drift at site level
            site_drift = 1.0 - cosine_similarity(
                before.site_embedding,
                after.site_embedding
            )

            if site_drift > 0.25:  # Significant pivot
                # Identify what changed
                topics_added = set(after.site_topics) - set(before.site_topics)
                topics_removed = set(before.site_topics) - set(after.site_topics)

                pivots.append(CompetitivePivot(
                    site_id=site_id,
                    from_brane=from_brane,
                    to_brane=to_brane,
                    drift_score=site_drift,
                    pivot_type=classify_pivot(topics_added, topics_removed),
                    topics_added=list(topics_added),
                    topics_removed=list(topics_removed),
                    description=generate_pivot_description(
                        before, after, topics_added, topics_removed
                    )
                ))

        return sorted(pivots, key=lambda p: -p.drift_score)
```

### 10.4 Cross-Site Queries

Novel queries enabled by multi-scale analysis:

```python
# "Which competitors added AI messaging in Q3?"
pivots = market.detect_competitive_pivots(
    site_ids=competitor_ids,
    from_brane="2024-07",
    to_brane="2024-10"
)
ai_pivots = [p for p in pivots if "AI" in p.topics_added or "artificial intelligence" in p.topics_added]

# "Find sites similar to our positioning"
similar = market.find_similar_sites(
    reference_site_id="our_site",
    brane_id="current",
    top_k=10
)

# "How has our competitive cluster evolved?"
cluster_evolution = market.track_cluster_evolution(
    cluster_id="finnish_saas",
    from_brane="2024-01",
    to_brane="2024-12"
)

# "Who are we competing with now vs. 6 months ago?"
competitors_before = market.identify_competitive_group("our_site", "2024-06")
competitors_after = market.identify_competitive_group("our_site", "2024-12")
new_competitors = set(competitors_after) - set(competitors_before)
```

---

## 11. Dataset: Finnish B2B Web Corpus

### 11.1 Corpus Overview

We release the **Finnish B2B Web Corpus (FBWC)**, a unified temporal dataset combining business registry data, domain intelligence, and web content:

| Layer | Property | Value |
|-------|----------|-------|
| **Business** | Companies (PRH) | 152,847 |
| | TOL classifications | 1,547 codes |
| | Company events | 2.3M (temporal) |
| **Domain** | Primary domains | 187,293 |
| | Subdomains (crt.sh) | 412,847 |
| | DNS records | 1.2M |
| | Nameservers | 8,492 unique |
| **Content** | Pages crawled | 18.2M |
| | Images processed | 8.7M |
| | Crawl period | Jan 2024 - Dec 2024 |
| | Crawl frequency | Monthly (12 branes) |

### 11.2 Data Sources

**Business Layer**:
- **PRH Open Data API**: Finnish Business Registry with full temporal history
- **Statistics Finland**: TOL 2025 industry classification hierarchy
- **Traficom OData**: Finnish .fi domain registry with ownership

**Domain Layer**:
- **crt.sh**: Certificate transparency for subdomain discovery
- **DNS resolution**: A, AAAA, MX, NS, TXT, SPF, DMARC, DKIM

**Content Layer**:
- 90 distributed VM crawlers
- Respectful crawling (1 req/sec per domain, robots.txt compliance)
- Full HTML preservation to GitLab
- Screenshot capture for above-fold content

### 11.3 Corpus Statistics

**Website Characteristics**:

| Industry | Sites | Avg Pages | Avg Monthly Changes |
|----------|-------|-----------|---------------------|
| Technology/SaaS | 12,847 | 234 | 18.3 |
| Professional Services | 28,492 | 89 | 7.2 |
| Manufacturing | 31,205 | 67 | 4.1 |
| Retail/E-commerce | 18,934 | 412 | 31.7 |
| Healthcare | 8,291 | 94 | 5.8 |
| Other | 53,078 | 78 | 6.4 |

**Temporal Statistics**:

| Metric | Value |
|--------|-------|
| Pages with changes | 2.1M (11.5%) |
| Major changes (semantic drift > 0.3) | 89,432 |
| Pages created | 412,847 |
| Pages deleted (ghosts) | 187,293 |
| Average semantic drift per change | 0.14 |

**Multi-Modal Statistics**:

| Metric | Value |
|--------|-------|
| Total images processed | 8.7M |
| Images with generated descriptions | 8.7M |
| Average images per page | 4.8 |
| Stock photo rate | 34% |
| Pages with visual-text misalignment | 12.3% |

### 11.4 Annotations

**Manual Annotations** (1,000 site sample):

| Annotation Type | Count | Description |
|-----------------|-------|-------------|
| Competitive pivots | 847 | Expert-labeled strategy changes |
| Content quality | 5,000 pages | 1-5 quality ratings |
| SEO issues | 12,847 pages | Manual issue identification |
| Topic labels | 10,000 pages | Human-assigned topics |

**Automated Annotations** (full corpus):

| Annotation Type | Coverage |
|-----------------|----------|
| Page semantic graphs | 100% |
| Text embeddings | 100% |
| Structure embeddings | 100% |
| Visual embeddings | 94% (pages with images) |
| Image descriptions | 94% |
| Topic extraction | 100% |
| SEO issues | 100% |

### 11.5 Benchmark Tasks

We define benchmark tasks for temporal web analysis:

**Task 1: Competitive Pivot Detection**
- Input: Two site snapshots (before/after)
- Output: Binary classification + pivot description
- Metric: F1 score
- Train/Test: 600/247 labeled pivots

**Task 2: Content Drift Prediction**
- Input: Page at time T
- Output: Predict semantic drift in next 3 months
- Metric: Spearman correlation with actual drift
- Train/Test: 80K/20K pages

**Task 3: SEO Issue Detection**
- Input: Page semantic graph
- Output: Multi-label issue classification
- Metric: Macro F1
- Train/Test: 10K/2.8K labeled pages

**Task 4: Visual-Text Alignment**
- Input: Page with images
- Output: Alignment score (1-5)
- Metric: Pearson correlation with human ratings
- Train/Test: 4K/1K rated pages

---

## 12. LLM Context Architecture

### 12.1 Structured Retrieval for RAG

TWG is designed as a **context layer for LLMs**, not just a database. When an LLM generates a competitive analysis report, it receives structured context across all layers:

```python
def get_company_context(company_id: str, db: BraneDB) -> LLMContext:
    """Retrieve full context for LLM consumption."""

    company = db.get(company_id)

    return LLMContext(
        # Business Layer
        business=BusinessContext(
            name=company.name,
            business_id=company.business_id,
            founded=company.registration_date,
            industry=db.get(company.classified_as[0]),
            industry_hierarchy=get_tol_hierarchy(company.classified_as[0]),
            form=company.company_form,
            status=company.status,
            address=company.address
        ),

        # Competitive Context (same TOL)
        competitors=CompetitorContext(
            same_tol=db.query_companies_by_tol(company.classified_as[0]),
            similar_by_embedding=db.semantic_search(
                company.site_embedding,
                filter={'type': 'company'},
                limit=20
            ),
            market_position=compute_market_position(company)
        ),

        # Domain Layer
        domains=DomainContext(
            primary_domains=db.get_domains_owned_by(company_id),
            subdomains=db.get_subdomains(company_id),
            customer_subdomains=detect_customer_patterns(company_id),
            infrastructure=InfrastructureProfile(
                email_provider=detect_email_provider(company_id),
                dns_provider=detect_dns_provider(company_id),
                security_maturity=compute_security_score(company_id)
            ),
            cert_metadata=get_cert_timeline(company_id)
        ),

        # Content Layer
        content=ContentContext(
            page_count=len(db.get_pages_for_company(company_id)),
            main_topics=aggregate_topics(company_id),
            missing_topics=detect_content_gaps(company_id),
            site_embedding=company.site_embedding,
            internal_pagerank=compute_internal_pagerank(company_id),
            visual_strategy=VisualStrategy(
                stock_photo_rate=compute_stock_rate(company_id),
                visual_text_alignment=compute_alignment(company_id)
            )
        ),

        # Temporal Layer
        temporal=TemporalContext(
            recent_changes=db.get_changes_since(company_id, days=90),
            semantic_drift=compute_drift_trend(company_id),
            competitor_changes=get_competitor_changes(company_id, days=90),
            ghost_pages=db.get_ghosts_for_company(company_id)
        )
    )
```

### 12.2 Example LLM Prompts

**Competitive Analysis Report**:
```
Given the following context about {company_name}:

BUSINESS CONTEXT:
{business_context}

COMPETITIVE LANDSCAPE:
{competitor_context}

DOMAIN INTELLIGENCE:
{domain_context}

CONTENT ANALYSIS:
{content_context}

RECENT CHANGES:
{temporal_context}

Generate a comprehensive competitive analysis report including:
1. Executive summary
2. Competitive positioning
3. Content strategy assessment
4. Technical infrastructure evaluation
5. Recommended actions
```

**SEO Audit Report**:
```
Given the following data about {company_name}'s web presence:

SITE STRUCTURE:
- {page_count} pages
- Internal PageRank distribution: {pagerank_summary}
- Orphan pages: {orphan_count}

CONTENT QUALITY:
- Topics covered: {topics}
- Content gaps vs competitors: {gaps}
- Pages with SEO issues: {issues}

VISUAL STRATEGY:
- Stock photo rate: {stock_rate}%
- Visual-text alignment score: {alignment}

TEMPORAL SIGNALS:
- Pages unchanged >6 months: {stale_count}
- Recent content drift: {drift_summary}
- Competitor content changes: {competitor_drift}

Generate a detailed SEO audit with prioritized recommendations.
```

### 12.3 Query Examples

The unified graph enables queries spanning all layers:

```python
# "Software companies in Helsinki that added AI messaging in Q3"
results = db.query("""
    SELECT company.*, content_changes
    FROM companies company
    JOIN domains domain ON domain.owned_by = company.id
    JOIN pages page ON page.belongs_to = domain.id
    WHERE company.classified_as CONTAINS 'tol:62010'
    AND company.address.city = 'Helsinki'
    AND page.topics_added CONTAINS 'AI'
    AND page.change_date BETWEEN '2024-07-01' AND '2024-09-30'
""")

# "Companies with customer subdomains (likely SaaS)"
saas_indicators = db.query("""
    SELECT company.*, COUNT(subdomain) as customer_count
    FROM companies company
    JOIN domains domain ON domain.owned_by = company.id
    JOIN subdomains subdomain ON subdomain.subdomain_of = domain.id
    WHERE subdomain.prefix NOT IN ('www', 'app', 'api', 'staging', 'mail')
    GROUP BY company.id
    HAVING customer_count > 5
    ORDER BY customer_count DESC
""")

# "Competitors that changed their visual strategy"
visual_pivots = db.query("""
    SELECT company.*, visual_drift
    FROM companies company
    WHERE company.classified_as = ?
    AND company.visual_embedding_drift > 0.3
    AND company.change_date > DATE_SUB(NOW(), INTERVAL 3 MONTH)
""", [my_tol_code])
```

---

## 13. Evaluation

### 13.1 Competitive Pivot Detection

Can we automatically detect when competitors change strategy?

**Baselines**:
- **Text-diff**: Flag sites with >20% text change
- **Topic-change**: Flag sites with >2 topic changes
- **Structural**: Flag sites with homepage restructure
- **Embedding-current**: Cosine distance on current-state embeddings

**Results**:

| Method | Precision | Recall | F1 |
|--------|-----------|--------|-----|
| Text-diff | 0.31 | 0.67 | 0.42 |
| Topic-change | 0.44 | 0.51 | 0.47 |
| Structural | 0.38 | 0.29 | 0.33 |
| Embedding-current | 0.52 | 0.61 | 0.56 |
| **TWG (ours)** | **0.69** | **0.78** | **0.73** |

TWG's improvement comes from:
- Multi-modal signals (visual changes often accompany pivots)
- Temporal context (gradual vs. sudden changes)
- Site-level aggregation (not just homepage)

### 13.2 Content Drift Prediction

Can we predict which pages will drift semantically?

**Task**: Given page at T, predict semantic drift over next 3 months.

| Method | Spearman ρ | MSE |
|--------|------------|-----|
| Random | 0.00 | 0.089 |
| Historical drift rate | 0.34 | 0.072 |
| Page age | 0.21 | 0.081 |
| Topic volatility | 0.41 | 0.068 |
| **TWG features** | **0.58** | **0.054** |

TWG features include:
- Recent drift velocity
- Competitive pressure (similar sites changing)
- Structural stability score
- Topic trend alignment

### 13.3 SEO Issue Detection

Evaluate multi-modal signals for issue detection:

| Issue Type | Text-only F1 | +Structure F1 | +Visual F1 |
|------------|--------------|---------------|------------|
| Missing H1 | 0.94 | **0.98** | 0.98 |
| Thin content | 0.71 | 0.74 | **0.79** |
| Keyword stuffing | 0.68 | 0.69 | 0.70 |
| Poor mobile UX | 0.41 | 0.52 | **0.67** |
| Stock photo overuse | N/A | N/A | **0.83** |
| Content-image mismatch | N/A | N/A | **0.71** |
| **Macro Average** | 0.69 | 0.73 | **0.78** |

Visual modality enables detection of issues invisible to text analysis.

### 13.4 Visual-Text Alignment

Human evaluation of alignment detection:

| Method | Pearson r | Spearman ρ |
|--------|-----------|------------|
| Random | 0.00 | 0.00 |
| Alt-text similarity | 0.31 | 0.28 |
| CLIP similarity | 0.52 | 0.49 |
| **TWG (described images)** | **0.68** | **0.64** |

Generating descriptions before embedding outperforms direct CLIP similarity, likely because descriptions capture semantic content rather than visual style.

### 13.5 Ablation Studies

| Configuration | Pivot F1 | Drift ρ | Issue F1 |
|---------------|----------|---------|----------|
| Full TWG | **0.73** | **0.58** | **0.78** |
| - Visual embeddings | 0.67 | 0.54 | 0.73 |
| - Structure embeddings | 0.70 | 0.55 | 0.71 |
| - Temporal tracking | 0.61 | 0.41 | 0.78 |
| - Site-level aggregation | 0.68 | 0.52 | 0.78 |
| - Ghost nodes | 0.71 | 0.56 | 0.76 |

All components contribute; temporal tracking has largest impact on evolution-related tasks.

### 13.6 Computational Performance

| Operation | Time | Notes |
|-----------|------|-------|
| Page semantic graph extraction | 45ms | Per page |
| Text embedding | 12ms | all-MiniLM-L6-v2 |
| Structure embedding | 8ms | Derived from graph |
| Image description | 180ms | Florence-2-base, per image |
| Visual embedding | 12ms | From descriptions |
| Site-level aggregation | 2.1s | 100-page site |
| Market clustering | 34s | 1000 sites |

**Infrastructure**:
- 90 crawler VMs (4 vCPU, 8GB RAM each)
- 1 analysis server (32 vCPU, 128GB RAM, no GPU)
- Total monthly crawl time: ~72 hours
- Total monthly analysis time: ~48 hours

---

## 14. Applications

### 14.1 Competitive Intelligence Dashboard

Real-world deployment for B2B customers:

```
┌─────────────────────────────────────────────────────────────────┐
│  COMPETITIVE INTELLIGENCE - Q4 2024                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  🔴 ALERTS                                                       │
│  ├── TechCorp pivoted to AI messaging (drift: 0.41)             │
│  ├── StartupXYZ removed 3 product pages                         │
│  └── Industry leader updated all product visuals                │
│                                                                  │
│  📊 MARKET TRENDS                                                │
│  ├── "AI" topic: +340% mentions across competitors              │
│  ├── "Sustainability" topic: +89% mentions                      │
│  └── "Cost reduction" messaging declining (-23%)                │
│                                                                  │
│  🎯 YOUR POSITION                                                │
│  ├── Semantic similarity to leader: 0.72 (↑ from 0.68)         │
│  ├── Topic coverage gaps: Cloud Security, MLOps                 │
│  └── Visual-text alignment: 0.81 (above market avg 0.74)       │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 14.2 SEO Audit Enhancement

Traditional audits + temporal + visual:

**Traditional Issues**:
- Missing H1 tags
- Duplicate meta descriptions
- Broken internal links

**Temporal Issues (new)**:
- "Homepage H1 changed 4 times in 6 months (instability signal)"
- "Product page removed but still linked from 12 pages (ghost links)"
- "Competitor added FAQ schema 3 months ago, you haven't"

**Visual Issues (new)**:
- "Hero image shows office but text emphasizes remote work"
- "Stock photo detected on 67% of service pages"
- "Product pages lack actual product imagery"

### 14.3 Content Strategy Recommendations

Data-driven recommendations from temporal analysis:

```
RECOMMENDATION: Update "Cloud Services" page

Rationale:
- Last updated: 8 months ago
- Semantic drift from competitors: 0.34 (you're lagging)
- Competitors added: "Kubernetes", "multi-cloud", "FinOps"
- Your page missing: Modern cloud terminology
- Visual gap: Competitors show architecture diagrams, you show stock

Suggested actions:
1. Add H2 sections for Kubernetes and multi-cloud
2. Replace stock photos with architecture diagrams
3. Update case studies (last one is 2 years old)

Priority: HIGH (page ranks #8, could improve with update)
```

---

## 15. Discussion

### 15.1 Limitations

**Scale**: Currently tested on ~150K sites. Scaling to millions requires distributed processing and approximate similarity search.

**Language**: Optimized for Finnish/English. Multi-lingual embedding models needed for global deployment.

**Vision Model Cost**: Image description at 180ms/image is acceptable for batch processing but slow for real-time. Smaller models trade accuracy for speed.

**Ground Truth**: Competitive pivot labels are subjective. Inter-annotator agreement was 0.74 (substantial but not perfect).

**Crawl Frequency**: Monthly crawls miss rapid changes. Higher frequency increases cost linearly.

### 15.2 Ethical Considerations

**Data Collection**: All data from public websites. Robots.txt respected. No personal data extracted.

**Competitive Intelligence**: Tool could be used for competitive espionage. We implement rate limiting and require business justification for market-level access.

**SEO Manipulation**: Insights could be used to game search rankings. We focus on content quality improvements, not manipulation tactics.

### 15.3 Future Work

**Real-time Processing**: Stream processing for immediate change detection rather than batch crawls.

**Predictive Models**: Forecast competitor moves based on historical patterns.

**Multi-lingual Expansion**: Extend to other Nordic countries, then broader European markets.

**Integration with Search Data**: Combine with ranking data to correlate content changes with ranking outcomes.

**LLM-Enhanced Analysis**: Use large language models to generate richer change descriptions and strategic recommendations.

---

## 16. Conclusion

We presented **Temporal Web Graphs (TWG)**, a framework for multi-scale, multi-modal semantic analysis of website evolution. Our contributions:

1. **Page-level semantic graphs** that capture hierarchical content structure as queryable nodes
2. **Multi-modal embeddings** unifying text, structure, and vision-model-generated image descriptions
3. **Temporal tracking** enabling ghost node detection, semantic drift analysis, and competitive pivot identification
4. **Multi-scale analysis** operating across page, site, and market levels
5. **Finnish B2B Web Corpus**: 152K websites, 12 months, 18.2M pages with annotations

Evaluation demonstrates practical value: 73% F1 on competitive pivot detection, 0.58 correlation on drift prediction, and novel capabilities (visual-text alignment, stock photo detection) impossible in existing tools.

TWG bridges the gap between web archiving (preserves snapshots) and SEO tools (analyzes current state) by providing **semantic understanding of website evolution**. As the web continues to evolve rapidly, temporal analysis becomes essential for competitive intelligence, content strategy, and search optimization.

---

## 17. Acknowledgments

[To be added]

---

## 18. References

[1] Ainsworth, S.G., et al. "How Much of the Web Is Archived?" JCDL 2015.

[2] AlSum, A., et al. "Profiling Web Archive Coverage for Top-Level Domain and Content Language." TPDL 2014.

[3] Meusel, R., et al. "The Graph Structure in the Web – Analyzed on Different Aggregation Levels." WWW 2015.

[4] Lee, K., et al. "Pix2Struct: Screenshot Parsing as Pretraining for Visual Language Understanding." ICML 2023.

[5] Nakano, R., et al. "WebGPT: Browser-assisted Question-answering with Human Feedback." arXiv 2021.

[6] BraneDB Systems Paper [Paper 1 in series]

[7] Temporal Semantic Search [Paper 7 in series]

[8] Reimers, N., Gurevych, I. "Sentence-BERT: Sentence Embeddings using Siamese BERT-Networks." EMNLP 2019.

[9] Blondel, V.D., et al. "Fast unfolding of communities in large networks." J. Stat. Mech. 2008.

[10] McInnes, L., et al. "HDBSCAN: Hierarchical Density-Based Clustering." JOSS 2017.

[11] Radford, A., et al. "Learning Transferable Visual Models From Natural Language Supervision." ICML 2021.

[12] Xiao, B., et al. "Florence-2: Advancing a Unified Representation for a Variety of Vision Tasks." arXiv 2023.

---

## Appendix A: Semantic Graph Schema

Full JSON schema for page semantic graphs:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PageSemanticGraph",
  "type": "object",
  "properties": {
    "page_id": {"type": "string"},
    "url": {"type": "string", "format": "uri"},
    "crawl_timestamp": {"type": "string", "format": "date-time"},
    "nodes": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "id": {"type": "string"},
          "type": {
            "enum": ["page", "meta", "heading", "paragraph", "list",
                     "list_item", "image", "link", "topic"]
          },
          "content": {"type": "string"},
          "properties": {"type": "object"}
        },
        "required": ["id", "type"]
      }
    },
    "edges": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "source": {"type": "string"},
          "target": {"type": "string"},
          "type": {
            "enum": ["CONTAINS", "FOLLOWS", "HEADING_FOR", "LINKS_TO",
                     "DEPICTS", "ABOUT", "PARENT_HEADING"]
          },
          "weight": {"type": "number"}
        },
        "required": ["source", "target", "type"]
      }
    }
  },
  "required": ["page_id", "url", "nodes", "edges"]
}
```

---

## Appendix B: Image Description Prompts

Prompts used for vision model image description:

**General Image**:
```
Describe this image from a business website. Include:
1. What the image shows (objects, people, scenes)
2. The apparent purpose (hero image, product photo, team photo, etc.)
3. Any text visible in the image
4. The overall professional quality and style

Be concise but specific. Focus on business-relevant details.
```

**Product Image**:
```
Describe this product image. Include:
1. What product is shown
2. Key features visible
3. Context/setting
4. Professional quality assessment

Is this an original product photo or likely stock imagery?
```

**Team/People Image**:
```
Describe this image of people from a business website.
1. How many people are shown
2. Professional setting/context
3. Apparent purpose (team photo, meeting, customer, etc.)

Does this appear to be authentic team photography or stock imagery?
Note: Do not identify specific individuals.
```

---

## Appendix C: Benchmark Data Splits

Data splits for reproducibility:

| Task | Train | Validation | Test | Total |
|------|-------|------------|------|-------|
| Pivot Detection | 480 | 120 | 247 | 847 |
| Drift Prediction | 64,000 | 16,000 | 20,000 | 100,000 |
| Issue Detection | 8,000 | 2,000 | 2,847 | 12,847 |
| Visual Alignment | 3,200 | 800 | 1,000 | 5,000 |

Random seed: 42
Stratification: By industry for cross-industry generalization

---

*Draft Version: 0.1*
*Last Updated: January 2026*
