---
title: Filter Syntax Reference
description: Complete filter grammar for search and path patterns
---

# Filter Syntax Reference

BraneDB uses a Typesense-compatible filter syntax for search and path pattern filters.

## Basic Operators

### Equality

```
field:value
```

```javascript
db.search('entities', 'query', { filter_by: 'type:company' });
db.search('entities', 'query', { filter_by: 'status:active' });
```

### Not Equal

```
field:!=value
```

```javascript
db.search('entities', 'query', { filter_by: 'status:!=inactive' });
```

### Greater Than

```
field:>number
field:>=number
```

```javascript
db.search('entities', 'query', { filter_by: 'employees:>100' });
db.search('entities', 'query', { filter_by: 'revenue:>=1000000' });
```

### Less Than

```
field:<number
field:<=number
```

```javascript
db.search('entities', 'query', { filter_by: 'price:<500' });
db.search('entities', 'query', { filter_by: 'age:<=30' });
```

### In List

```
field:[value1,value2,value3]
```

```javascript
db.search('entities', 'query', { filter_by: 'type:[company,domain,dns]' });
db.search('entities', 'query', { filter_by: 'status:[active,pending]' });
```

### Range

```
field:[min..max]
```

```javascript
db.search('entities', 'query', { filter_by: 'price:[100..500]' });
db.search('entities', 'query', { filter_by: 'employees:[10..100]' });
```

## Logical Operators

### AND

```
condition1 && condition2
```

```javascript
db.search('entities', 'query', { 
  filter_by: 'type:company && status:active' 
});

db.search('entities', 'query', { 
  filter_by: 'type:company && status:active && employees:>50' 
});
```

### OR

```
condition1 || condition2
```

```javascript
db.search('entities', 'query', { 
  filter_by: 'type:company || type:domain' 
});
```

### Grouping with Parentheses

```
(condition1 || condition2) && condition3
```

```javascript
db.search('entities', 'query', { 
  filter_by: 'type:company && (status:active || status:pending)' 
});

db.search('entities', 'query', { 
  filter_by: '(type:company || type:domain) && status:active' 
});
```

## Operator Precedence

1. Parentheses `()`
2. Comparison operators (`:`, `:!=`, `:>`, etc.)
3. AND `&&`
4. OR `||`

```javascript
// These are equivalent:
'type:company && status:active || type:domain'
'(type:company && status:active) || type:domain'

// Use parentheses to change precedence:
'type:company && (status:active || status:pending)'
```

## Field Types

### String Fields

```javascript
'name:Acme'
'type:company'
'status:!=inactive'
'type:[company,domain]'
```

### Numeric Fields

```javascript
'employees:50'
'employees:>100'
'employees:>=100'
'employees:<50'
'employees:<=50'
'price:[100..500]'
```

### Boolean Fields

```javascript
'active:true'
'verified:false'
```

### Array Fields

Filters match if ANY element in the array matches:

```javascript
// Document: { tags: ['tech', 'finance', 'startup'] }
'tags:tech'        // ✓ matches
'tags:finance'     // ✓ matches
'tags:healthcare'  // ✗ no match
```

## Complete Grammar

```ebnf
filter      = or_expr
or_expr     = and_expr ( "||" and_expr )*
and_expr    = term ( "&&" term )*
term        = "(" filter ")" | condition
condition   = field operator value

field       = identifier
operator    = ":" | ":!=" | ":>" | ":>=" | ":<" | ":<="
value       = string | number | list | range

string      = [a-zA-Z0-9_-]+
number      = [0-9]+ ("." [0-9]+)?
list        = "[" value ("," value)* "]"
range       = "[" number ".." number "]"
```

## Examples

### E-commerce

```javascript
// Active products in electronics, sorted by price
db.search('products', 'laptop', {
  filter_by: 'category:electronics && status:active && price:[500..2000]',
  sort_by: 'price:asc'
});
```

### Company Registry

```javascript
// Active software companies with >10 employees
db.search('entities', 'software', {
  filter_by: 'type:company && status:active && employees:>10'
});
```

### Content Management

```javascript
// Published posts in tech or business categories
db.search('posts', 'startup', {
  filter_by: 'status:published && (category:tech || category:business)'
});
```

### User Management

```javascript
// Verified users who are admins or moderators
db.search('users', 'john', {
  filter_by: 'verified:true && role:[admin,moderator]'
});
```

## Path Pattern Filters

The same syntax works in path pattern node filters:

```javascript
// Active domains only
db.traverse('entities', seeds, '-owns-> domain[status:active]');

// DNS records that are MX or A type
db.traverse('entities', seeds, '-has_dns-> dns[record_type:[MX,A]]');

// Companies with >100 employees
db.traverse('entities', seeds, '<-owns- company[employees:>100]');
```

## Error Handling

Invalid filters throw an `InvalidSchema` error:

```javascript
try {
  db.search('entities', 'query', { filter_by: 'invalid::syntax' });
} catch (e) {
  console.error(e.message); // "Invalid filter condition: invalid::syntax"
}
```

Common errors:
- Missing field name: `:value`
- Invalid operator: `field::value`
- Unclosed brackets: `field:[a,b`
- Invalid number in comparison: `field:>abc`
