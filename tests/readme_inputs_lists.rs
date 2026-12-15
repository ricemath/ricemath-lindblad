//! Checks the layout of the input lists in README.md.

const README: &str = include_str!("../README.md");

/// One input item: name, type, unit, meaning and limits.
struct Item<'a> {
    name: &'a str,
    ty: &'a str,
    unit: &'a str,
    meaning: &'a str,
    limits: Option<&'a str>,
}

fn parse(line: &str) -> Option<Item<'_>> {
    let (name, rest) = line.strip_prefix("- `")?.split_once("` (`")?;
    let (ty, rest) = rest.split_once("`, ")?;
    // A unit can hold parentheses, so the unit ends at the first "): ".
    let (unit, text) = rest.split_once("): ")?;
    let unit = match unit {
        "no unit" => unit,
        other => other.strip_prefix("unit ")?,
    };
    let text = text.strip_suffix('.')?;
    let (meaning, limits) = match text.split_once(". Limits: ") {
        Some((m, l)) => (m, Some(l)),
        None => (text, None),
    };
    Some(Item {
        name,
        ty,
        unit,
        meaning,
        limits,
    })
}

/// For each "Inputs" label: the text before it in the section, and the list lines below it.
fn input_lists() -> Vec<(&'static str, Vec<&'static str>)> {
    README
        .split("\n### ")
        .filter_map(|s| s.split_once("\n- **Inputs:**\n\n"))
        .map(|(before, after)| {
            (
                before,
                after.lines().take_while(|l| !l.is_empty()).collect(),
            )
        })
        .collect()
}

/// The `name: type` pairs of the first signature in `text`, without `self`.
fn parameters(text: &str) -> Vec<(&str, &str)> {
    let Some(args) = text
        .split_once("pub fn ")
        .and_then(|(_, s)| s.split_once('('))
        .and_then(|(_, s)| s.split_once(") ->").or_else(|| s.split_once(");")))
    else {
        return Vec::new();
    };
    // Split at the commas outside `<...>`, so `&Model<'_, T>` stays whole.
    let mut depth = 0_i32;
    args.0
        .split(move |c| {
            depth += i32::from(c == '<') - i32::from(c == '>');
            c == ',' && depth == 0
        })
        .filter_map(|p| p.split_once(':'))
        .map(|(n, t)| (n.trim(), t.trim()))
        .collect()
}

#[test]
fn no_input_table_header_is_left() {
    assert!(!README.contains("| Name | Type | Unit | Meaning | Limits |"));
}

#[test]
fn every_inputs_label_has_a_list_of_items() {
    let mut lists = input_lists();
    assert_eq!(lists.len(), README.matches("**Inputs:**").count());
    assert!(!lists.is_empty());
    // A function without inputs has a sentence that starts with "None." and no list.
    lists.retain(|(_, lines)| !lines.first().is_some_and(|l| l.starts_with("None.")));
    for (before, lines) in lists {
        assert!(!lines.is_empty());
        let items: Vec<Item<'_>> = lines
            .iter()
            .map(|l| parse(l).unwrap_or_else(|| panic!("bad item: {l}")))
            .collect();
        for (name, ty) in parameters(before) {
            assert!(
                items.iter().any(|i| i.name == name && i.ty == ty),
                "no item for {name}: {ty}"
            );
        }
    }
}

#[test]
fn empty_units_read_no_unit_and_limits_add_to_the_meaning() {
    for (_, lines) in input_lists() {
        for item in lines.iter().filter_map(|l| parse(l)) {
            let empty = ["", "none", "-", "—", "dimensionless", "no unit", "n/a"];
            assert!(
                item.unit == "no unit" || !empty.contains(&item.unit),
                "{}: unit {}",
                item.name,
                item.unit
            );
            if let Some(limits) = item.limits {
                assert!(!limits.is_empty());
                assert!(!limits.eq_ignore_ascii_case(item.meaning), "{}", item.name);
            }
        }
    }
}

#[test]
fn no_table_has_four_or_more_columns() {
    for line in README.lines().map(str::trim_start) {
        if line.starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table: {line}");
        }
    }
}
