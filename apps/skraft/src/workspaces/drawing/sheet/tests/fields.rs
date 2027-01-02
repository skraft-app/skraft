use super::*;

#[test]
fn fields_are_filled_and_unknown_ones_kept() {
    let f = Fields { document: "Table.skraft", sheet: "Plan", number: 2, count: 3, scale: Some(0.1), values: None };
    assert_eq!(f.fill("{document} · {sheet} {sheet.number}/{sheet.count} · {scale}", &[]), "Table.skraft · Plan 2/3 · 1:10");
    assert_eq!(f.fill("{nope} and {", &[]), "{nope} and {");
    assert_eq!(f.fill("{date}", &[]).len(), 10, "dd/mm/yyyy");
}

#[test]
fn a_field_is_filled_from_the_nearest_value() {
    let (mut e, sheet, i) = sheet_with_a_composition();
    let text = |s: &str| Some(skraft_model::Value::Text(s.into()));
    let set = |on, value| Operation::SetField { on, key: "user.client".into(), value };
    let p = e.document().drawing().presentation_of(sheet).unwrap().id;
    e.apply(set(skraft_model::FieldOn::Presentation(p), text("Martin"))).unwrap();
    let fill = |e: &Editor, path: &[Id]| {
        let f = Fields { document: "", sheet: "", number: 1, count: 1, scale: None, values: Some((e.document(), sheet)) };
        f.fill("{client} {autre}", path)
    };
    assert_eq!(fill(&e, &[i]), "Martin {autre}", "from the presentation; one without a value left");
    e.apply(set(skraft_model::FieldOn::Occurrence(i), text("Dupont"))).unwrap();
    assert_eq!(fill(&e, &[i]), "Dupont {autre}");
    assert_eq!(fill(&e, &[]), "Martin {autre}", "not under the occurrence");
    assert_eq!(custom_fields(["client".to_owned(), "scale".to_owned(), "sheet.number".to_owned()]), vec!["client".to_owned()]);
}
