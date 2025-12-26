---
title: Path Patterns
description: Graph traversal query language
---

# Path Patterns

Path patterns let you query specific paths through the graph using an intuitive syntax.

## Basic Syntax

```
-edge_type-> target_type[filter]
```

Components:
- **Direction**: `-edge->` (outbound) or `<-edge-` (inbound)
- **Edge type**: The relationship name (from your document arrays)
- **Target type**: Optional node type filter
- **Filter**: Optional property filter in brackets

## Examples

### Simple Traversal

```javascript
// Company → Domains
db.traverse('entities', ['company:1'], '-owns-> domain');
```

### Chained Traversal

```javascript
// Company → Domain → DNS records
db.traverse('entities', ['company:1'], '-owns-> domain -has_dns-> dns');
```

### With Filters

```javascript
// Only MX records
db.traverse('entities', ['company:1'], 
  '-owns-> domain -has_dns-> dns[record_type:MX]'
);

// Active domains only
db.traverse('entities', ['company:1'], 
  '-owns-> domain[status:active]'
);
```

### Inbound Edges

```javascript
// What companies own this domain?
db.traverse('entities', ['domain:acme.fi'], '<-owns-');

// What points to this TOL code?
db.traverse('entities', ['tol:62010'], '<-classified_as-');
```

### Recursive Traversal

```javascript
// All ancestors (0 or more hops)
db.traverse('entities', ['tol:62010'], '-child_of->*');

// All ancestors (1 or more hops)
db.traverse('entities', ['tol:62010'], '-child_of->+');
```

## Complete Grammar

```
pattern     = step+
step        = direction edge_type modifer? target?
direction   = "-" | "<-"
edge_type   = identifier
modifier    = "*" | "+"
target      = identifier? filter?
filter      = "[" condition "]"
condition   = field ":" value
            | field ":!=" value
            | field ":" "[" value ("," value)* "]"
            | field ":>" number
            | field ":>=" number
            | field ":<" number
            | field ":<=" number
            | condition "&&" condition
            | condition "||" condition
```

## Direction Reference

| Syntax | Direction | Meaning |
|--------|-----------|---------|
| `-owns->` | Outbound | Follow edges where this node is the source |
| `<-owns-` | Inbound | Follow edges where this node is the target |

## Modifier Reference

| Syntax | Hops | Description |
|--------|------|-------------|
| `->` | Exactly 1 | Single hop |
| `->*` | 0 or more | Recursive, includes start node |
| `->+` | 1 or more | Recursive, excludes start node |

## Filter Reference

Filters in `[brackets]` use the same syntax as search filters:

```javascript
// Equality
'dns[record_type:MX]'

// Not equal
'company[status:!=inactive]'

// Numeric comparison
'company[employees:>100]'

// In list
'entity[type:[company,domain]]'

// Combined
'company[status:active && employees:>50]'
```

## Return Value

```typescript
interface PathResult {
  nodes: PathNode[];
  edges: Edge[];
}

interface PathNode {
  id: string;
  document: object | null;
  depth: number;      // Distance from seed
  path: string[];     // IDs leading to this node
}

interface Edge {
  source: string;
  target: string;
  edge_type: string;
}
```

## Use Cases

### Find Infrastructure

```javascript
// All DNS records for a company
db.traverse('entities', ['company:acme'],
  '-owns-> domain -has_dns-> dns'
);
```

### Classify Entities

```javascript
// Find all companies in a TOL category (and subcategories)
db.traverse('entities', ['tol:62'],
  '<-child_of-* <-classified_as-'
);
```

### Impact Analysis

```javascript
// What depends on this DNS server?
db.traverse('entities', ['dns:ns1.provider.com'],
  '<-has_dns- <-owns-'
);
```

### Relationship Discovery

```javascript
// Find shared infrastructure between companies
const companyAInfra = db.traverse('entities', ['company:a'], '-owns->* domain');
const companyBInfra = db.traverse('entities', ['company:b'], '-owns->* domain');
// Compare node sets for overlap
```

## Performance Tips

1. **Limit results**: Use `max_results` parameter
   ```javascript
   db.traverse('entities', seeds, pattern, 1000);
   ```

2. **Filter early**: Put filters on intermediate nodes
   ```javascript
   // Good: filter at domain level
   '-owns-> domain[status:active] -has_dns-> dns'
   
   // Less efficient: filter only at end
   '-owns-> domain -has_dns-> dns[status:active]'
   ```

3. **Avoid unbounded recursion** on large graphs
   ```javascript
   // Be careful with * on highly connected graphs
   '-related_to->*'  // Could expand entire graph
   ```

4. **Use specific edge types** when possible
   ```javascript
   // Better
   '-owns-> domain'
   
   // Slower (checks all edge types)
   '-> domain'
   ```
