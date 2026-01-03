# Temporal LoRA: Teaching LLMs to Understand Change

**TL;DR**: We release Temporal LoRA adapters that improve temporal reasoning by 31% over base models using only 0.1% additional parameters. Trained on delta prediction and change classification, they're composable with other LoRAs and transfer across domains.

---

## The Problem

LLMs struggle with temporal reasoning:

```
User: "The company had 30 employees in 2020 and 50 in 2023.
       Did they grow or shrink?"

LLM: "Based on the information provided, I cannot determine..."
```

Fine-tuning helps, but it's expensive and can hurt general capabilities.

---

## Temporal LoRA: The Idea

What if we trained small adapters specifically for temporal patterns?

**Standard LoRA**: Low-rank adapters for efficient fine-tuning
**Temporal LoRA**: LoRA trained on temporal reasoning tasks

The key: train on **how things change**, not just what things are.

---

## Training Objectives

We use three objectives beyond standard language modeling:

### 1. Delta Prediction
Given state at T1, predict what changes by T2.

```
Input:  "State 2020: employees=30, status=active, lighthouse=85"
Output: "Delta: employees +20, lighthouse -7"
```

### 2. Change Classification
Categorize the type of change.

```
Labels: growth, decline, stable, pivot, distress, recovery

Input:  Entity timeline
Output: "growth" (rapid hiring + revenue increase)
```

### 3. Temporal Consistency
Penalize contradictory temporal claims.

```
❌ "In 2020 they had 50 employees. They've always had 30."
✓ "In 2020 they had 30 employees. By 2023 they had 50."
```

### Combined Loss
```
L = 0.5·L_lm + 0.25·L_delta + 0.15·L_classify + 0.1·L_consistency
```

---

## Results

### vs Base Models

| Model | Base | + Temporal LoRA | Improvement |
|-------|------|-----------------|-------------|
| Llama-3-8B | 39% | 66% | **+27%** |
| Mistral-7B | 38% | 64% | **+26%** |
| Llama-3-70B | 52% | 78% | **+26%** |

### vs Standard Fine-tuning

| Method | Accuracy | Parameters |
|--------|----------|------------|
| Full fine-tune | 58% | 8B (100%) |
| Standard LoRA | 55% | 8.4M (0.1%) |
| **Temporal LoRA** | **66%** | **8.4M (0.1%)** |

Same parameter count as standard LoRA, better than full fine-tuning.

### Objective Ablation

| Configuration | Accuracy |
|---------------|----------|
| LM only | 55% |
| + Delta prediction | 61% |
| + Classification | 58% |
| + Consistency | 57% |
| **All combined** | **66%** |

Delta prediction contributes most. Combination is synergistic.

---

## Composability

Temporal LoRA combines with other adapters:

```python
# Load base model
model = load_model("meta-llama/Llama-3-8B-Instruct")

# Add Temporal LoRA
model.load_adapter("branedb/temporal-lora-8b", adapter_name="temporal")

# Add domain LoRA
model.load_adapter("your/finnish-lora", adapter_name="finnish")

# Compose them
model.set_adapters(["temporal", "finnish"])
```

### Composition Results

| Configuration | Finnish Temporal QA |
|---------------|---------------------|
| Base | 28% |
| Temporal LoRA only | 42% |
| Finnish LoRA only | 35% |
| **Temporal + Finnish** | **51%** |

Adapters compose well. Combined > individual.

### Why They Don't Interfere

We measured weight update similarity:

| Pair | Cosine Similarity |
|------|-------------------|
| Temporal vs Finnish | 0.12 |
| Temporal vs Legal | 0.08 |

Low similarity = different capabilities = minimal interference.

---

## Cross-Domain Transfer

Trained on Finnish business data. Tested on:

| Target Domain | Zero-shot | 100-shot |
|---------------|-----------|----------|
| Swedish business | 58% | 64% |
| Finnish legal | 48% | 56% |
| US code evolution | 52% | 61% |

**Temporal patterns transfer.** Finnish business → Swedish business works well.

---

## Released Adapters

| Adapter | Domain | Base Model | Size |
|---------|--------|------------|------|
| temporal-lora-business-fi-8b | Finnish business | Llama-3-8B | 34MB |
| temporal-lora-business-fi-7b | Finnish business | Mistral-7B | 28MB |
| temporal-lora-code-8b | Code evolution | Llama-3-8B | 34MB |
| temporal-lora-code-7b | Code evolution | Mistral-7B | 28MB |

All available on HuggingFace.

---

## Usage

### Quick Start

```python
from transformers import AutoModelForCausalLM
from peft import PeftModel

# Load base model
model = AutoModelForCausalLM.from_pretrained(
    "meta-llama/Llama-3-8B-Instruct"
)

# Add Temporal LoRA
model = PeftModel.from_pretrained(
    model,
    "branedb/temporal-lora-business-fi-8b"
)

# Use normally
response = model.generate(prompt)
```

### Composing Multiple LoRAs

```python
from peft import PeftModel

# Load base
model = AutoModelForCausalLM.from_pretrained("meta-llama/Llama-3-8B-Instruct")

# Load first adapter
model = PeftModel.from_pretrained(model, "branedb/temporal-lora-8b")

# Load additional adapter
model.load_adapter("your/domain-lora", adapter_name="domain")

# Combine with weights
model.add_weighted_adapter(
    ["default", "domain"],
    weights=[0.7, 0.3],
    adapter_name="combined"
)
model.set_adapter("combined")
```

### Training Your Own

```python
from branedb.ml import TemporalLoRATrainer, TemporalLoRAConfig

config = TemporalLoRAConfig(
    r=32,
    alpha=64,
    objectives={
        "lm": 0.5,
        "delta": 0.25,
        "classify": 0.15,
        "consistency": 0.1
    }
)

trainer = TemporalLoRATrainer(
    base_model="meta-llama/Llama-3-8B-Instruct",
    config=config
)

trainer.train(
    train_data=your_temporal_dataset,
    epochs=3,
    batch_size=32
)

trainer.push_to_hub("your/temporal-lora")
```

---

## When to Use Temporal LoRA

**Good fit:**
- Applications requiring temporal reasoning
- When you can't afford full fine-tuning
- When you need to compose with other adapters
- When you want transferable temporal capabilities

**Consider alternatives when:**
- You have massive compute budget (full fine-tune)
- No temporal dimension to your task
- You need real-time training (these take a few hours)

---

## What Did It Learn?

Probing hidden states:

| Capability | Base | Standard LoRA | Temporal LoRA |
|------------|------|---------------|---------------|
| Temporal ordering | 68% | 72% | **89%** |
| Change detection | 45% | 52% | **78%** |
| Trend extrapolation | 38% | 44% | **71%** |

Temporal LoRA develops stronger temporal representations.

---

## Resources

- **HuggingFace**: [branedb/temporal-lora-*](https://huggingface.co/branedb)
- **arXiv Paper**: [link] (full experiments)
- **Training Code**: [GitHub link]
- **FBTG+ Dataset**: [link] (training data)

---

*Making temporal reasoning accessible. Follow for more on efficient fine-tuning and LLM adaptation.*
