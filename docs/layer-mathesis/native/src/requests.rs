use crate::util::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub fn number(url: &str) -> Result<u128> {
    require(
        matches(
            r"^https://github.com/the-omega-institute/trureturing-requests/issues/[1-9][0-9]{0,19}$",
            url,
        ),
        "invalid formalization request URL",
    )?;
    url.rsplit('/')
        .next()
        .unwrap_or("")
        .parse()
        .map_err(|_| invalid("invalid request number"))
}
pub fn result_requests(mapping: &Value) -> Result<Vec<Value>> {
    let mut grouped: BTreeMap<u128, (String, BTreeSet<String>)> = BTreeMap::new();
    for (id, row) in object(&mapping["results"])? {
        let Some(link) = row.get("formalization_request") else {
            continue;
        };
        let m = object(link)?;
        require(
            m.len() == 2 && m.contains_key("label") && m.contains_key("url"),
            format!("#{id}: formalization_request needs label and url"),
        )?;
        let url = string(&link["url"])?;
        let label = string(&link["label"])?;
        let n = number(url)?;
        require(
            !label.trim().is_empty()
                && label == label.trim()
                && label.chars().count() <= 300
                && !label.contains(['\n', '\r']),
            format!("#{id}: formalization request needs a plain readable label"),
        )?;
        require(
            row["comparison_verdict"] != "same",
            format!("#{id}: an exactly covered result cannot request another proof"),
        )?;
        grouped
            .entry(n)
            .or_insert_with(|| (url.to_owned(), BTreeSet::new()))
            .1
            .insert(label.to_owned());
    }
    Ok(grouped.into_values().map(|(url, labels)| json!({"url": url, "label": labels.into_iter().collect::<Vec<_>>().join("; ")})).collect())
}
