# FBTG+: A Multi-Modal Temporal Dataset for Business AI

**TL;DR**: We release FBTG+ (Finnish Business Temporal Graph Plus), a unique dataset combining 10 years of company registry data, financial records, web presence, and technical infrastructure for 300K Finnish companies. It's the first dataset enabling research on multi-modal temporal reasoning for business intelligence.

---

## Why Another Dataset?

Existing business datasets have limitations:

| Dataset | Problem |
|---------|---------|
| SEC filings | US public companies only, text only |
| Crunchbase | Startup-focused, limited history |
| Common Crawl | No structure, sporadic temporal coverage |
| OpenCorporates | Registry only, no web/financial signals |

**None combine**:
- Complete national coverage (not just funded startups)
- Multi-modal signals (registry + financial + web + infrastructure)
- Deep temporal history (10+ years)
- Ground truth labels (bankruptcies, acquisitions)

---

## What's in FBTG+

### Data Layers

```
┌─────────────────────────────────────────────────────────────────┐
│                        FBTG+ DATA STACK                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  REGISTRY (PRH)           FINANCIAL              WEB PRESENCE  │
│  ├── Company ID           ├── Revenue            ├── DOM diffs │
│  ├── Status               ├── Profit             ├── Lighthouse│
│  ├── Employees            ├── Assets             ├── Link graph│
│  └── Industry             └── Liabilities        └── Content   │
│                                                                 │
│  INFRASTRUCTURE           RELATIONSHIPS          GROUND TRUTH  │
│  ├── DNS records          ├── Subdomain patterns ├── Bankruptcy│
│  ├── SPF/DMARC/DKIM       ├── Shared contacts    ├── Acquisition│
│  ├── TLS certificates     ├── Link connections   ├── Dormancy  │
│  └── Subdomains           └── IP co-location     └── Growth    │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Scale

| Component | Count |
|-----------|-------|
| Companies | 312,847 |
| Domains | 487,293 |
| Web pages | 11.2M |
| DNS records | 2.1M |
| Temporal snapshots | 40 (quarterly, 2015-2024) |

### Ground Truth Labels

| Event | Count | Use Case |
|-------|-------|----------|
| Bankruptcy | 14,892 | Prediction |
| Acquisition | 8,234 | Detection |
| Dormancy | 25,431 | Status change |
| High growth | 19,847 | Trend analysis |
| Decline | 17,923 | Risk detection |

---

## What Makes This Unique

### 1. Multi-Modal Signals
Most datasets have one signal type. We have six:
- **Registry**: Official company status
- **Financial**: Revenue, profit, assets
- **Web content**: Full rendered DOM
- **Quality metrics**: Lighthouse scores over time
- **Infrastructure**: DNS, TLS, email security
- **Relationships**: Inferred from patterns

### 2. Temporal Depth
Quarterly snapshots for 10 years. Track evolution, not just current state.

```javascript
// Get company timeline
const timeline = await db.getTimeline('companies', 'company:1234567-8');
// Returns 40 snapshots with state at each quarter
```

### 3. Hidden Relationship Discovery
We infer B2B relationships from technical artifacts:

```
Subdomain pattern:  client.agency.fi
Inference:          Agency serves Client

Shared email:       ceo@company-a.fi appears on company-b.fi
Inference:          Personnel connection

IP co-location:     Same server hosting
Inference:          Shared infrastructure/vendor
```

### 4. Completely Novel
This data isn't in any LLM's training set. Clean evaluation, no memorization confounds.

---

## Benchmark Tasks

### Task 1: Temporal State QA
```
Q: "How many employees did Company X have in 2020?"
Input: Company ID, year
Output: Employee count

Metric: Exact match accuracy
```

### Task 2: Business Health Prediction
```
Input: 12 months of multi-modal signals
Output: Bankruptcy within next 12 months?

Metric: AUC-ROC, Precision@K
```

### Task 3: Evolution Summarization
```
Input: Company timeline (2018-2023)
Output: Natural language summary of evolution

Metric: ROUGE-L, factual accuracy
```

### Task 4: Relationship Discovery
```
Input: Company domain, signals
Output: Business relationships (clients, partners, vendors)

Metric: Precision@K, Recall@K
```

---

## Baseline Results

### Business Health Prediction (Bankruptcy, 12-month horizon)

| Model | AUC | Precision@100 |
|-------|-----|---------------|
| Logistic (registry only) | 0.72 | 0.45 |
| XGBoost (registry only) | 0.78 | 0.52 |
| **XGBoost (all signals)** | **0.84** | **0.61** |
| Temporal GNN | 0.86 | 0.64 |

**Key finding**: Multi-modal signals improve prediction by 12%.

### Signal Correlations

| Signal A | Signal B | Correlation | Lag |
|----------|----------|-------------|-----|
| Lighthouse drop | Bankruptcy | 0.34 | 6-12 months |
| DMARC removal | Status change | 0.28 | 3-6 months |
| Employee decline | Revenue decline | 0.67 | 0-3 months |

Web quality degradation predicts business distress. This is novel.

---

## Data Format

### BraneDB Native (Recommended)
```python
from branedb import BraneDB

db = BraneDB('fbtg_plus.db')

# Get company at specific time
company = db.at('2020-Q4').get('companies', 'company:1234567-8')

# Get full timeline
timeline = db.get_timeline('companies', 'company:1234567-8')

# Get delta between years
delta = db.get_delta('companies', '2020-Q4', '2021-Q4')
```

### HuggingFace Dataset
```python
from datasets import load_dataset

dataset = load_dataset("branedb/fbtg-plus")

# Temporal QA split
qa_data = dataset["temporal_qa"]

# Prediction split
pred_data = dataset["prediction"]
```

### Export Formats

| Format | Use Case | Size |
|--------|----------|------|
| BraneDB (SQLite) | Full temporal queries | 45GB |
| Parquet | ML training | 28GB |
| JSON Lines | Streaming | 52GB |

---

## Example: Company Evolution

```json
{
  "company_id": "1234567-8",
  "timeline": [
    {
      "snapshot": "2020-Q4",
      "registry": {"employees": 30, "status": "active"},
      "financial": {"revenue": 2500000},
      "web": {"lighthouse": 85, "pages": 12},
      "dns": {"spf": "pass", "dmarc": "reject"}
    },
    {
      "snapshot": "2021-Q4",
      "registry": {"employees": 45, "status": "active"},
      "financial": {"revenue": 4200000},
      "web": {"lighthouse": 82, "pages": 18},
      "dns": {"spf": "pass", "dmarc": "reject"}
    },
    {
      "snapshot": "2022-Q4",
      "registry": {"employees": 52, "status": "active"},
      "financial": {"revenue": 5100000},
      "web": {"lighthouse": 71, "pages": 24},
      "dns": {"spf": "pass", "dmarc": "none"}
    }
  ],
  "events": ["rapid_growth"],
  "signals": {
    "lighthouse_trend": "declining",
    "employee_trend": "growing",
    "dmarc_degradation": true
  }
}
```

---

## Getting the Data

### HuggingFace
```bash
pip install datasets
```

```python
from datasets import load_dataset
dataset = load_dataset("branedb/fbtg-plus")
```

### Direct Download
```bash
wget https://data.branedb.dev/fbtg-plus/fbtg_plus.db.gz
gunzip fbtg_plus.db.gz
```

### Sample (1K companies for development)
```bash
wget https://data.branedb.dev/fbtg-plus/fbtg_plus_sample.db
```

---

## Ethical Considerations

**Data sources**: All data is from public sources:
- PRH registry (public record)
- Financial disclosures (legally required)
- Website content (publicly accessible)
- DNS/TLS (public infrastructure)

**Privacy**: No personal data beyond public business disclosures.

**License**: CC-BY 4.0 for research and legitimate business use.

---

## Resources

- **arXiv Paper**: [link] (dataset paper with statistics)
- **HuggingFace**: [link] (download and dataloader)
- **GitHub**: [link] (preprocessing code, benchmarks)
- **BraneDB**: [link] (temporal database for full functionality)

---

*Releasing data to advance temporal AI research. Follow for updates on benchmarks and new baselines.*
