---
name: branedb-memory
description: >-
  Use the BraneDB memory tools (remember / recall / checkpoint) to persist and
  retrieve knowledge ACROSS sessions, when they're available (an MCP server
  named "branedb-memory" is connected). Reach for `recall` at the START of a
  task to surface what you already learned in prior sessions before asking the
  user or re-deriving it; `remember` to store a durable fact, decision, or
  preference the moment it's established; `checkpoint` at the end of a session or
  a meaningful milestone. Triggers: "remember this", "what do you know about…",
  "what did we decide", "last time", "my preference is…", picking up work from a
  previous session, or any moment you wish you still had context that an earlier
  session built. This is cross-session memory, NOT the within-codebase retrieval
  skill (that's branedb-retrieval).
---

# BraneDB agent memory

BraneDB's memory MCP gives you **persistent, cross-session memory**: things you
learn in one conversation survive into the next. It's backed by a temporal graph
("query the surface, access the bulk") — you read consolidated *summaries* first
and drill into specific memories only when needed.

Three tools, no more. The whole value is using them at the right moments.

## When this skill applies

Only when the memory MCP is connected (tools `remember`, `recall`, `checkpoint`
are available — typically exposed by an MCP server named `branedb-memory`). If
they aren't present, this skill doesn't apply.

## The reflexes

| Moment | Do this |
|---|---|
| **Starting a task** that might relate to past work | `recall(<the topic>)` *before* asking the user or rebuilding context — you may already know it. |
| A **durable fact / decision / preference** is established | `remember(<one distilled sentence>)` immediately, with tags. |
| User says "remember…", "my preference is…", "we decided…" | `remember(...)` — that's an explicit instruction. |
| **End of session** or a milestone | `checkpoint(<label>)` — snapshots the session and generates summaries. |
| "What do you know about X?", "what did we decide on Y?" | `recall(X)` — lead with what memory returns, don't guess. |

## `remember(content, tags?)`

Store **one distilled fact**, not raw transcript. Good memories are atomic and
durable:

- ✅ "User prefers Rust for performance-critical code."
- ✅ "We chose Postgres over SQLite for Atlas because of concurrent writes."
- ✅ "The CSV import bug was a BOM marker; fixed by reading as utf-8-sig."
- ❌ A whole paragraph of conversation, or ephemeral chatter ("user said hi").

Use `tags` to cluster related memories (e.g. `["preference"]`, `["atlas","bug"]`)
— tags become topic nodes that get their own consolidated summaries.

## `recall(query, mode?, limit?)`

Retrieve relevant memories. It **leads with consolidated topic summaries** (the
cheap "surface") and then lists the specific memories — read the summary first,
then drill in. `mode` is `semantic` (default — matches by meaning, not keywords),
`text` (keyword), or `hybrid`.

**Recall early.** The biggest failure mode is re-asking the user something a past
session already established. Before asking "what's your preferred X?", `recall`
it.

## `checkpoint(label?)`

Commit a snapshot of the session. This is the **consolidation event**: it
generates a *session summary* (what was learned/changed since the last
checkpoint) and refreshes *topic summaries* for tags touched this session. Call
it at the end of a session or a meaningful milestone (e.g. after finishing a
feature). Use a descriptive label (e.g. `"atlas-auth-design"`).

## Guardrails

1. **Recall before asking or assuming.** Memory is only useful if you check it.
   Make `recall` your first move on anything that could have prior context.
2. **Distill, don't dump.** `remember` clean facts — memory you can't cheaply
   recall later is noise. One idea per call.
3. **Don't fabricate.** If `recall` returns nothing, say so and proceed; don't
   invent a "remembered" fact.
4. **Tag for topics.** Tags drive the topic summaries that make recall fast —
   a few consistent tags beat none.
5. **Checkpoint to consolidate.** Summaries (the recall "surface") are generated
   at `checkpoint`; without it, recall still works but won't have fresh
   summaries. Checkpoint at natural endpoints.

## Typical flow

**Resuming work:**
→ `recall("the auth work we were doing")` → read the topic summary + memories →
continue where the last session left off, no re-briefing needed.

**During work, a decision lands:**
→ `remember("Switched Atlas auth to short-lived JWTs with a refresh endpoint", tags:["atlas","auth","decision"])`.

**Wrapping up:**
→ `checkpoint("atlas-auth-jwt")` → session + topic summaries generated for next time.
