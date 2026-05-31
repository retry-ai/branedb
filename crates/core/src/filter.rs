use serde_json::Value;

#[derive(Debug, Clone)]
pub enum FilterOp {
    Eq(String, String),      // field:value
    Ne(String, String),      // field:!=value
    In(String, Vec<String>), // field:[a,b,c]
    Gt(String, f64),         // field:>100
    Gte(String, f64),        // field:>=100
    Lt(String, f64),         // field:<100
    Lte(String, f64),        // field:<=100
    Range(String, f64, f64), // field:[100..200]
    And(Box<FilterOp>, Box<FilterOp>),
    Or(Box<FilterOp>, Box<FilterOp>),
}

impl FilterOp {
    /// Parse a filter string like "type:company && status:active"
    pub fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();

        // Handle OR (lowest precedence)
        if let Some(pos) = Self::find_logical_op(input, "||") {
            let left = Self::parse(&input[..pos])?;
            let right = Self::parse(&input[pos + 2..])?;
            return Ok(FilterOp::Or(Box::new(left), Box::new(right)));
        }

        // Handle AND
        if let Some(pos) = Self::find_logical_op(input, "&&") {
            let left = Self::parse(&input[..pos])?;
            let right = Self::parse(&input[pos + 2..])?;
            return Ok(FilterOp::And(Box::new(left), Box::new(right)));
        }

        // Handle parentheses
        if input.starts_with('(') && input.ends_with(')') {
            return Self::parse(&input[1..input.len() - 1]);
        }

        // Parse single condition
        Self::parse_condition(input)
    }

    fn find_logical_op(input: &str, op: &str) -> Option<usize> {
        let mut depth = 0;
        let chars: Vec<char> = input.chars().collect();
        let op_chars: Vec<char> = op.chars().collect();

        for i in 0..chars.len() {
            match chars[i] {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ if depth == 0 => {
                    if chars[i..].iter().take(op_chars.len()).eq(op_chars.iter()) {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn parse_condition(input: &str) -> Result<Self, String> {
        let input = input.trim();

        // field:!=value
        if let Some(pos) = input.find(":!=") {
            let field = input[..pos].trim().to_string();
            let value = input[pos + 3..].trim().to_string();
            return Ok(FilterOp::Ne(field, value));
        }

        // field:>=value
        if let Some(pos) = input.find(":>=") {
            let field = input[..pos].trim().to_string();
            let value: f64 = input[pos + 3..]
                .trim()
                .parse()
                .map_err(|_| format!("Invalid number in filter: {}", input))?;
            return Ok(FilterOp::Gte(field, value));
        }

        // field:<=value
        if let Some(pos) = input.find(":<=") {
            let field = input[..pos].trim().to_string();
            let value: f64 = input[pos + 3..]
                .trim()
                .parse()
                .map_err(|_| format!("Invalid number in filter: {}", input))?;
            return Ok(FilterOp::Lte(field, value));
        }

        // field:>value
        if let Some(pos) = input.find(":>") {
            let field = input[..pos].trim().to_string();
            let value: f64 = input[pos + 2..]
                .trim()
                .parse()
                .map_err(|_| format!("Invalid number in filter: {}", input))?;
            return Ok(FilterOp::Gt(field, value));
        }

        // field:<value
        if let Some(pos) = input.find(":") {
            if input[pos + 1..].starts_with('<') {
                let field = input[..pos].trim().to_string();
                let value: f64 = input[pos + 2..]
                    .trim()
                    .parse()
                    .map_err(|_| format!("Invalid number in filter: {}", input))?;
                return Ok(FilterOp::Lt(field, value));
            }
        }

        // field:[a,b,c] or field:[100..200]
        if let Some(pos) = input.find(":[") {
            // The list/range must be terminated with a closing ']'. Without this
            // guard, inputs like "x:[" slice input[pos+2..len-1] with start > end
            // and panic. When it does end with ']', the ']' sits at len-1 and is
            // distinct from (and after) the '[' at pos+1, so the slice is valid.
            if !input.ends_with(']') {
                return Err(format!("Unterminated list/range in filter: {}", input));
            }
            let field = input[..pos].trim().to_string();
            let bracket_content = &input[pos + 2..input.len() - 1];

            // Check for range: [100..200]
            if bracket_content.contains("..") {
                let parts: Vec<&str> = bracket_content.split("..").collect();
                if parts.len() == 2 {
                    let min: f64 = parts[0]
                        .trim()
                        .parse()
                        .map_err(|_| format!("Invalid range min: {}", parts[0]))?;
                    let max: f64 = parts[1]
                        .trim()
                        .parse()
                        .map_err(|_| format!("Invalid range max: {}", parts[1]))?;
                    return Ok(FilterOp::Range(field, min, max));
                }
            }

            // Otherwise it's an IN list
            let values: Vec<String> = bracket_content
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            return Ok(FilterOp::In(field, values));
        }

        // field:value (simple equality)
        if let Some(pos) = input.find(':') {
            let field = input[..pos].trim().to_string();
            let value = input[pos + 1..].trim().to_string();
            return Ok(FilterOp::Eq(field, value));
        }

        Err(format!("Invalid filter condition: {}", input))
    }

    /// Check if a document matches this filter
    pub fn matches(&self, doc: &Value) -> bool {
        match self {
            FilterOp::Eq(field, value) => Self::get_field_value(doc, field)
                .map(|v| Self::value_equals(&v, value))
                .unwrap_or(false),
            FilterOp::Ne(field, value) => Self::get_field_value(doc, field)
                .map(|v| !Self::value_equals(&v, value))
                .unwrap_or(true),
            FilterOp::In(field, values) => Self::get_field_value(doc, field)
                .map(|v| values.iter().any(|val| Self::value_equals(&v, val)))
                .unwrap_or(false),
            FilterOp::Gt(field, num) => Self::get_field_number(doc, field)
                .map(|v| v > *num)
                .unwrap_or(false),
            FilterOp::Gte(field, num) => Self::get_field_number(doc, field)
                .map(|v| v >= *num)
                .unwrap_or(false),
            FilterOp::Lt(field, num) => Self::get_field_number(doc, field)
                .map(|v| v < *num)
                .unwrap_or(false),
            FilterOp::Lte(field, num) => Self::get_field_number(doc, field)
                .map(|v| v <= *num)
                .unwrap_or(false),
            FilterOp::Range(field, min, max) => Self::get_field_number(doc, field)
                .map(|v| v >= *min && v <= *max)
                .unwrap_or(false),
            FilterOp::And(left, right) => left.matches(doc) && right.matches(doc),
            FilterOp::Or(left, right) => left.matches(doc) || right.matches(doc),
        }
    }

    fn get_field_value(doc: &Value, field: &str) -> Option<Value> {
        // Special handling for "type" field: if not present, infer from ID prefix
        if field == "type" {
            if let Some(v) = doc.get("type") {
                return Some(v.clone());
            }
            // Infer type from ID prefix (e.g., "domain:xxx" -> "domain")
            if let Some(id) = doc.get("id").and_then(|v| v.as_str()) {
                if let Some(prefix) = id.split(':').next() {
                    return Some(Value::String(prefix.to_string()));
                }
            }
            return None;
        }
        doc.get(field).cloned()
    }

    fn get_field_number(doc: &Value, field: &str) -> Option<f64> {
        doc.get(field)
            .and_then(|v| v.as_f64().or_else(|| v.as_i64().map(|i| i as f64)))
    }

    fn value_equals(v: &Value, s: &str) -> bool {
        match v {
            Value::String(vs) => vs == s,
            Value::Number(n) => n.to_string() == s,
            Value::Bool(b) => b.to_string() == s,
            Value::Array(arr) => arr.iter().any(|item| Self::value_equals(item, s)),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_simple_eq() {
        let filter = FilterOp::parse("type:company").unwrap();
        let doc = json!({ "type": "company", "name": "Acme" });
        assert!(filter.matches(&doc));

        let doc2 = json!({ "type": "domain", "name": "acme.fi" });
        assert!(!filter.matches(&doc2));
    }

    #[test]
    fn test_parse_and() {
        let filter = FilterOp::parse("type:company && status:active").unwrap();

        let doc1 = json!({ "type": "company", "status": "active" });
        assert!(filter.matches(&doc1));

        let doc2 = json!({ "type": "company", "status": "inactive" });
        assert!(!filter.matches(&doc2));
    }

    #[test]
    fn test_parse_or() {
        let filter = FilterOp::parse("type:company || type:domain").unwrap();

        let doc1 = json!({ "type": "company" });
        assert!(filter.matches(&doc1));

        let doc2 = json!({ "type": "domain" });
        assert!(filter.matches(&doc2));

        let doc3 = json!({ "type": "dns" });
        assert!(!filter.matches(&doc3));
    }

    #[test]
    fn test_parse_in() {
        let filter = FilterOp::parse("type:[company,domain]").unwrap();

        assert!(filter.matches(&json!({ "type": "company" })));
        assert!(filter.matches(&json!({ "type": "domain" })));
        assert!(!filter.matches(&json!({ "type": "dns" })));
    }

    #[test]
    fn test_parse_numeric() {
        let filter = FilterOp::parse("count:>10").unwrap();
        assert!(filter.matches(&json!({ "count": 15 })));
        assert!(!filter.matches(&json!({ "count": 5 })));

        let filter2 = FilterOp::parse("count:[10..20]").unwrap();
        assert!(filter2.matches(&json!({ "count": 15 })));
        assert!(!filter2.matches(&json!({ "count": 25 })));
    }

    #[test]
    fn test_parse_ne() {
        let filter = FilterOp::parse("status:!=inactive").unwrap();
        assert!(filter.matches(&json!({ "status": "active" })));
        assert!(!filter.matches(&json!({ "status": "inactive" })));
    }

    #[test]
    fn test_complex_filter() {
        let filter = FilterOp::parse("type:company && (status:active || status:pending)").unwrap();

        assert!(filter.matches(&json!({ "type": "company", "status": "active" })));
        assert!(filter.matches(&json!({ "type": "company", "status": "pending" })));
        assert!(!filter.matches(&json!({ "type": "company", "status": "inactive" })));
        assert!(!filter.matches(&json!({ "type": "domain", "status": "active" })));
    }

    #[test]
    fn test_unterminated_list_returns_err_not_panic() {
        // Previously these panicked via input[pos+2..len-1] with start > end.
        for input in ["x:[", "x:[a,b", "field:[", "y:[a"] {
            assert!(
                FilterOp::parse(input).is_err(),
                "expected Err for unterminated list {input:?}"
            );
        }
    }

    #[test]
    fn test_terminated_lists_still_parse() {
        assert!(FilterOp::parse("tags:[a,b,c]").is_ok());
        assert!(FilterOp::parse("score:[1..10]").is_ok());
        assert!(FilterOp::parse("tags:[]").is_ok());
    }
}
