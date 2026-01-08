# BraneDB Research Publications

**Strategy**: Multi-platform content distribution for maximum reach

---

## Content Distribution Strategy

Each paper becomes a **content package** distributed across platforms, tailored to each audience:

```mermaid
flowchart TB
    subgraph Research["RESEARCH"]
        arxiv[arXiv Paper]
        github[GitHub + HuggingFace]
        youtube[YouTube Explainer]
    end

    subgraph LongForm["LONG-FORM"]
        blog[Blog Post]
        medium[Medium]
        linkedin[LinkedIn Article]
        devto[Dev.to Tutorial]
    end

    subgraph ShortForm["SHORT-FORM"]
        twitter[Twitter Thread]
        reddit[Reddit Post]
        hn[HN Post]
    end

    arxiv --> blog
    blog --> twitter
    blog --> medium
    arxiv --> github
    medium --> linkedin
    linkedin --> devto
    twitter --> reddit
    reddit --> hn
    github --> youtube
```

---

## Platform Strategy

### Tier 1: Primary (Every Paper)

| Platform | Format | Audience | Goal |
|----------|--------|----------|------|
| **arXiv** | Full paper (8-15 pages) | Researchers, academics | Priority, citations, credibility |
| **Personal Blog** | Detailed post (10-15 min) | Technical practitioners | SEO, permanent home, full control |
| **GitHub/HuggingFace** | Code + models + data | Developers | Actual usage, stars, downloads |

### Tier 2: Amplification (Every Paper)

| Platform | Format | Audience | Goal |
|----------|--------|----------|------|
| **Twitter/X** | Thread (10-15 tweets) | ML community, researchers | Visibility, engagement, shares |
| **LinkedIn** | Article (5-7 min) | Business, enterprise AI | AI Studio visibility, B2B leads |
| **Reddit** | Discussion post | r/MachineLearning, r/LocalLLaMA | Community feedback, authenticity |

### Tier 3: Extended Reach (Select Papers)

| Platform | Format | Audience | Goal |
|----------|--------|----------|------|
| **Medium** | Adapted blog post | Broader tech audience | Discovery via algorithm |
| **Hacker News** | Short intro + link | Tech-savvy generalists | Traffic spike, credibility |
| **Dev.to** | Tutorial format | Developers | Practical adoption |
| **YouTube** | 10-15 min explainer | Visual learners | Long-term discovery |

---

## Content Formats by Platform

### arXiv Paper
```
- Full technical depth
- Formal structure (Abstract, Intro, Method, Experiments, Conclusion)
- All experiments and ablations
- References
- 8-15 pages typical
```

### Personal Blog Post
```
- Same depth as arXiv but more readable
- Conversational tone
- Code snippets throughout
- Diagrams and visualizations
- "Try it yourself" section
- Links to all resources
- 10-15 minute read
```

### Medium Post
```
- Adapted from blog (80% same content)
- More accessible intro (assume less background)
- Strong hook in first paragraph
- Medium-specific formatting (pull quotes, etc.)
- Link back to blog for full details
- 7-10 minute read
```

### LinkedIn Article
```
- Business-focused angle
- Lead with the problem and impact
- Less technical depth, more "why it matters"
- Clear value proposition
- Call to action (try the tool, read the paper)
- Mention AI Studio context
- 5-7 minute read
```

### Twitter/X Thread
```
Tweet 1: Hook + key result (with image/diagram)
Tweet 2-3: The problem we solved
Tweet 4-6: How it works (high level)
Tweet 7-8: Key results with numbers
Tweet 9: Code example or demo
Tweet 10: Links (paper, blog, code)
Tweet 11: Ask for feedback / retweets

Tips:
- First tweet must stand alone
- Include visuals (diagrams, results charts)
- Tag relevant people/accounts
- Post at peak times (US morning)
```

### Reddit Post
```
Title: Descriptive, not clickbait
Body:
- Brief intro (2-3 sentences)
- What we built and why
- Key results
- Honest limitations
- Links to resources
- "Would love feedback on X"

Subreddits:
- r/MachineLearning (research focus)
- r/LocalLLaMA (practical LLM focus)
- r/artificial (general AI)
- r/LanguageTechnology (NLP focus)

Tips:
- Be humble, not promotional
- Engage with every comment
- Don't cross-post spam
- Share genuine learnings, not just announcements
```

### Hacker News
```
Title: Factual, not hyperbolic
- "Show HN: BraneDB – Temporal knowledge graphs for RAG"
- NOT: "We revolutionized RAG with this one weird trick"

First comment: Brief explanation + links

Tips:
- Post and leave (don't over-engage)
- Let the work speak for itself
- Respond thoughtfully to criticism
- Best times: US morning, weekdays
```

### Dev.to Tutorial
```
- Practical, hands-on focus
- Step-by-step instructions
- Working code examples
- "Build X with Y" format
- Less theory, more doing
```

### YouTube Explainer (Optional)
```
- 10-15 minutes
- Visual explanations with diagrams
- Screen recordings of demos
- Face optional but helps engagement
- Chapters for navigation
- Links in description
```

---

## Papers Overview

### Paper 1: BraneDB Systems
**Core message**: "A temporal knowledge graph database for AI applications"

| Platform | Angle |
|----------|-------|
| arXiv | Full architecture and benchmarks |
| Blog | "Building a temporal database for RAG" |
| LinkedIn | "Why your RAG system needs to understand time" |
| Twitter | Thread on ghost nodes and temporal queries |
| Reddit | "We built an embedded temporal KG, here's what we learned" |
| Dev.to | "Getting started with BraneDB" tutorial |

### Paper 2: Temporal Hyper-Connections (Flagship)
**Core message**: "What DeepSeek's hyper-connections mean for RAG"

| Platform | Angle |
|----------|-------|
| arXiv | Full theory + experiments |
| Blog | "The DeepSeek insight applied to knowledge retrieval" |
| LinkedIn | "How transformers and knowledge bases solve the same problem" |
| Twitter | Thread connecting DeepSeek paper to RAG improvements |
| Reddit | "Delta-as-training-signal: Teaching LLMs about change" |
| HN | Show HN with theoretical + practical angles |
| Medium | "What DeepSeek's New Paper Means for RAG" (algorithm-friendly title) |

### Paper 3: Ghost-Aware Retrieval
**Core message**: "Retrieving what no longer exists"

| Platform | Angle |
|----------|-------|
| arXiv | Task formalization + benchmarks |
| Blog | "Ghost-aware RAG: Retrieving deleted entities" |
| LinkedIn | "Why your AI can't answer 'what happened to X?'" |
| Twitter | Thread on ghost nodes with examples |
| Reddit | "New retrieval task: What do you do when the answer was deleted?" |
| Dev.to | "Implementing ghost-aware retrieval" tutorial |

### Paper 4: FBTG+ Dataset
**Core message**: "A multi-modal temporal dataset for business AI"

| Platform | Angle |
|----------|-------|
| arXiv | Dataset paper with statistics and baselines |
| Blog | "Building a temporal dataset from Finnish business data" |
| LinkedIn | "10 years of Finnish business evolution in one dataset" |
| Twitter | Thread on dataset construction and what's unique |
| Reddit | "Releasing FBTG+: temporal business data for research" |
| HuggingFace | Dataset card with examples and dataloader |

### Paper 5: Structured Temporal Context
**Core message**: "How you format context matters for temporal reasoning"

| Platform | Angle |
|----------|-------|
| arXiv | Empirical study with ablations |
| Blog | "Structured context beats flat documents for temporal RAG" |
| LinkedIn | "Simple formatting change improves RAG accuracy 20%" |
| Twitter | Thread showing context format comparisons |
| Reddit | "Empirical: context structure matters more than we thought" |
| Medium | "One Simple Change That Improved Our RAG by 20%" |

### Paper 6: Temporal LoRA
**Core message**: "Lightweight adapters for temporal reasoning"

| Platform | Angle |
|----------|-------|
| arXiv | Method + experiments |
| Blog | "Training temporal understanding with LoRA" |
| LinkedIn | "Fine-tune temporal reasoning without breaking the bank" |
| Twitter | Thread on adapter composition |
| Reddit | "Releasing Temporal LoRA adapters for Llama/Mistral" |
| HuggingFace | Model cards with usage examples |
| Dev.to | "Using Temporal LoRA for your projects" tutorial |

### Paper 7: Multi-Agent Context Rot
**Core message**: "Why multi-agent systems forget and how temporal grounding fixes it"

| Platform | Angle |
|----------|-------|
| arXiv | Formalization + MATCH benchmark + experiments |
| Blog | "Why Your Multi-Agent System Forgets: Context Rot Across Agent Boundaries" |
| LinkedIn | "Multi-agent AI fails 40% of the time on temporal tasks—here's why" |
| Twitter | Thread on context rot failure modes with examples |
| Reddit | "We benchmarked AutoGen/CrewAI/LangGraph on temporal tasks—results are concerning" |
| HN | Show HN: MATCH benchmark for multi-agent temporal consistency |
| Medium | "The Hidden Reason Your AI Agents Keep Contradicting Each Other" |
| YouTube | Explainer with failure mode demos |

### Paper 8: Temporal Semantic Search
**Core message**: "Semantic search that understands when, not just what"

| Platform | Angle |
|----------|-------|
| arXiv | Change-point embeddings + hierarchical levels + semantic communities |
| Blog | "Semantic Search That Understands Time" |
| LinkedIn | "Why your vector DB can't answer 'what was similar to X in 2020?'" |
| Twitter | Thread on temporal embedding gap with Nokia pivot example |
| Reddit | "We added temporal embeddings to our KG—62x storage reduction, 85% accuracy improvement" |
| HN | Show HN: Point-in-time semantic search for knowledge graphs |
| Medium | "The Temporal Dimension Your Vector Database Forgot" |
| Dev.to | "Implementing temporal semantic search with all-MiniLM-L6-v2" |

---

## Release Calendar

### Week 1-2: Foundation
```
Monday:     Paper 1 (Systems) → arXiv
Tuesday:    Paper 1 → Blog + GitHub release
Wednesday:  Paper 1 → Twitter thread
Thursday:   Paper 1 → LinkedIn + Reddit
Friday:     Paper 4 (Dataset) → arXiv + HuggingFace

Monday:     Paper 4 → Blog
Tuesday:    Paper 4 → Twitter thread
Wednesday:  Paper 4 → LinkedIn + Reddit
Thursday:   Both → Dev.to tutorials
Friday:     Buffer / engagement
```

### Week 3-4: Validation
```
Monday:     Paper 5 (Empirical) → arXiv
Tuesday:    Paper 5 → Blog
Wednesday:  Paper 5 → Twitter + LinkedIn
Thursday:   Paper 5 → Reddit + Medium
Friday:     Buffer / engagement
```

### Week 5-6: Applications
```
Monday:     Paper 3 (Retrieval) → arXiv
Tuesday:    Paper 3 → Blog + code release
Wednesday:  Paper 3 → Twitter + LinkedIn
Thursday:   Paper 6 (LoRA) → arXiv + HuggingFace
Friday:     Paper 6 → Blog + Twitter

Monday:     Paper 6 → LinkedIn + Reddit
Tuesday:    Both → Dev.to tutorials
Wednesday:  Buffer / engagement
```

### Week 7-8: Theory (Flagship)
```
Monday:     Paper 2 (Hyper-Connections) → arXiv
Tuesday:    Paper 2 → Blog (detailed)
Wednesday:  Paper 2 → Twitter thread (main push)
Thursday:   Paper 2 → LinkedIn + HN
Friday:     Paper 2 → Reddit + Medium

Next week:  YouTube explainer (if doing video)
```

### Week 9-10: Multi-Agent (Capstone)
```
Monday:     Paper 7 (Context Rot) → arXiv + MATCH benchmark release
Tuesday:    Paper 7 → Blog (detailed)
Wednesday:  Paper 7 → Twitter thread (failure mode examples)
Thursday:   Paper 7 → LinkedIn + HN (Show HN: MATCH benchmark)
Friday:     Paper 7 → Reddit (r/MachineLearning, r/LocalLLaMA)

Monday:     Paper 7 → Medium
Tuesday:    Paper 7 → YouTube explainer (demo failure modes)
Wednesday:  Buffer / engagement
```

### Week 11-12: Semantic Search (Technical Deep-Dive)
```
Monday:     Paper 8 (Temporal Semantic) → arXiv
Tuesday:    Paper 8 → Blog (detailed with code examples)
Wednesday:  Paper 8 → Twitter thread (Nokia pivot example, storage reduction)
Thursday:   Paper 8 → LinkedIn + HN (Show HN: temporal embeddings)
Friday:     Paper 8 → Reddit (r/MachineLearning, r/LocalLLaMA)

Monday:     Paper 8 → Medium
Tuesday:    Paper 8 → Dev.to tutorial (implementing with MiniLM)
Wednesday:  Buffer / engagement
```

---

## Engagement Guidelines

### Do
- Respond to every comment/question
- Thank people for feedback
- Acknowledge limitations honestly
- Share credit with collaborators
- Cross-link between platforms
- Update posts with new info

### Don't
- Over-promote or spam
- Ignore criticism
- Post and disappear
- Use clickbait titles
- Cross-post identical content everywhere
- Argue with trolls

---

## Metrics to Track

| Platform | Key Metrics |
|----------|-------------|
| arXiv | Downloads, citations (long-term) |
| Blog | Page views, time on page, referrers |
| GitHub | Stars, forks, issues opened |
| HuggingFace | Downloads, likes |
| Twitter | Impressions, retweets, replies |
| LinkedIn | Views, reactions, comments |
| Reddit | Upvotes, comment quality |
| Medium | Reads, claps, followers |
| HN | Points, comments |

**Leading indicators**: Engagement (comments, questions)
**Lagging indicators**: Citations, GitHub stars, HF downloads

---

## File Structure

```mermaid
flowchart TB
    subgraph papers["docs/papers/"]
        readme["README.md"]

        subgraph paper1["Paper 1: BraneDB Systems"]
            p1a[01-arxiv-branedb-systems.md]
            p1b[01-blog-branedb-systems.md]
        end

        subgraph paper2["Paper 2: Temporal Hyper-Connections"]
            p2a[02-arxiv-*.md]
            p2b[02-blog-*.md]
        end

        more["... Papers 3-6 follow same pattern"]

        subgraph paper7["Paper 7: Multi-Agent Context Rot"]
            p7a[07-arxiv-multi-agent-context-rot.md]
            p7b[07-blog-multi-agent-context-rot.md]
        end

        subgraph paper8["Paper 8: Temporal Semantic Search"]
            p8a[08-arxiv-temporal-semantic-search.md]
            p8b[08-blog-temporal-semantic-search.md]
        end

        social[social-media-templates.md]
        assets["assets/ (diagrams, images)"]
    end
```

---

*Last Updated: January 2026*
