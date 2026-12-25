use super::vars_from_json;
use helixlang::{compile_with, expr::Value, Item, Var};

#[test]
fn results_and_drawing_presence_are_independent() {
    for traced in [false, true] {
        let run = |src| super::finish(src, &Default::default(), traced);
        for (source, result) in [
            ("null;", "null"),
            ("null", r#"{"type":"null","text":"null"}"#),
            ("1 + 1", r#"{"type":"int","text":"2"}"#),
            ("'a\\nb'", r#"{"type":"string","text":"a\nb"}"#),
            (
                "[9007199254740993]",
                r#"{"type":"list","text":"[9007199254740993]"}"#,
            ),
        ] {
            let json = run(source);
            assert!(json.contains(&format!("\"result\":{result}")), "{json}");
            assert!(json.contains("\"has_drawing\":false"), "{json}");
        }
        let mixed = run("draw circle([0,0],3); 5");
        assert!(mixed.contains("\"has_drawing\":true"), "{mixed}");
        assert!(
            mixed.contains(r#""result":{"type":"int","text":"5"}"#),
            "{mixed}"
        );
        assert!(run("item([],0)").contains("Bounds"));
    }
}

#[test]
fn expressions_receive_exact_numbers_nulls_and_nested_values() {
    let vars = vars_from_json(
        r#"{"vars":{
        "start":9007199254740992,
        "points":[[9007199254740993,3],[9007199254740998,7]],
        "controls":{"visible":true,"radius":4,"unused":null,"rows":[]},
        "labels":[{"cell":{"label":"001"}},null,4.5,false,""]
    }}"#,
    )
    .unwrap();
    let src = "map(@points, p => [first(@p) - @start, item(@p,1)]) as @path;
        draw line(@path);
        each @controls:rows as @p { draw circle(@p,5); }
        draw circle([1,3],if(@controls:visible,@controls:radius,1));
        draw text([0,0],first(@labels):cell:label);
        [@controls:unused,item(@labels,1),item(@labels,-1)] as @empty;";
    let fig = compile_with(src, &vars).unwrap();
    assert_eq!(
        fig.bindings["empty"],
        Value::List([Value::Null, Value::Null, Value::Text("".into())].into())
    );
    assert_eq!(fig.items.len(), 3);
    assert!(matches!(&fig.items[0],Item::Line{pts,..} if pts[0].x==1. && pts[1].x==6.));
    assert!(matches!(fig.items[1],Item::Circle{r,..} if r==4.));
    assert!(matches!(&fig.items[2],Item::Text{text,..} if text=="001"));
}

#[test]
fn json_numbers_keep_their_types_and_range() {
    for (text, expected) in [
        ("0", Value::Int(0)),
        ("-9223372036854775808", Value::Int(i64::MIN)),
        ("9223372036854775807", Value::Int(i64::MAX)),
        ("1.0", Value::Float(1.)),
        ("1e10", Value::Float(1e10)),
        ("-0.75", Value::Float(-0.75)),
    ] {
        let vars = vars_from_json(&format!(r#"{{"vars":{{"x":{text}}}}}"#)).unwrap();
        let value = Value::from(&vars["x"]);
        assert_eq!(value.type_name(), expected.type_name());
        assert_eq!(value, expected);
    }
    for text in ["9223372036854775808", "1e400", "-01", "1.", "1e+", "-.5"] {
        assert!(
            vars_from_json(&format!(r#"{{"vars":{{"x":{text}}}}}"#)).is_err(),
            "{text}"
        );
    }
}

#[test]
fn array_objects_keep_their_fields_when_an_unrelated_item_is_null() {
    let source = "first(@rows) as @row;
        draw text([0,0],@row:word);
        draw circle([first(item(@rows,1):point)-@start,0],2);
        draw line(item(@rows,2):polyline);";
    for tail in ["", ",null", ",false", ",[]"] {
        let data = format!(
            r#"{{"vars":{{"start":9007199254740992,"rows":[
                {{"word":"A"}},{{"point":[9007199254740993,0]}},{{"polyline":[[0,0],[3,4]]}}{tail}
            ]}}}}"#
        );
        let vars = vars_from_json(&data).unwrap();
        let figure = compile_with(source, &vars).unwrap();
        assert!(matches!(&figure.items[0], Item::Text { text, .. } if text == "A"));
        assert!(
            matches!(figure.items[1], Item::Circle { center, .. } if center.x == 1.)
        );
        assert!(matches!(&figure.items[2], Item::Line { pts, .. } if pts[1].x == 3.));
    }
}

#[test]
fn tagged_inputs_stay_compatible_and_invalid_tags_are_diagnosed() {
    let vars=vars_from_json(r#"{"vars":{"ink":{"word":"accent"},"a":{"point":[1,2]},"b":{"polyline":[[1,2],[3,4]]}}}"#).unwrap();
    assert!(matches!(vars["a"], Var::Point(1., 2.)));
    let fig =
        compile_with("draw circle(@a,3, fill=@ink); draw line(@b);", &vars).unwrap();
    assert_eq!(fig.items.len(), 2);
    for value in [
        r#"{"word":false}"#,
        r#"{"point":[1]}"#,
        r#"{"polyline":[[1,2],null]}"#,
    ] {
        assert!(
            vars_from_json(&format!(r#"{{"vars":{{"x":{value}}}}}"#)).is_err(),
            "{value}"
        );
    }
}

#[test]
fn duplicate_inputs_and_excessive_nesting_are_rejected() {
    for input in [
        r#"{"vars":{"x":1,"x":2}}"#,
        r#"{"vars":{"x":1},"tables":{"x":"pos\n1\n"}}"#,
        r#"{"vars":{"row":{"id":1,"id":2}}}"#,
    ] {
        assert!(vars_from_json(input).is_err(), "{input}");
    }
    let nested = format!(
        r#"{{"vars":{{"x":{}0{}}}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    );
    assert!(vars_from_json(&nested).is_err());
}

#[test]
fn abi_handles_keep_inputs_alive_and_outputs_independent() {
    use super::{
        hxs_alloc, hxs_compile, hxs_compile_traced_with_data, hxs_free, BUFFERS,
    };
    let put = |text: &str| {
        let ptr = hxs_alloc(text.len());
        BUFFERS.with_borrow_mut(|list| {
            let buf = list.iter_mut().find(|b| b.as_ptr() == ptr).unwrap();
            buf.copy_from_slice(text.as_bytes());
        });
        ptr
    };
    let take = |ptr: *mut u8| {
        let bytes = BUFFERS.with_borrow(|list| {
            list.iter().find(|b| b.as_ptr() == ptr).unwrap().clone()
        });
        assert_eq!(
            u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize,
            bytes.len() - 4
        );
        hxs_free(ptr, bytes.len());
        String::from_utf8(bytes[4..].to_vec()).unwrap()
    };
    let src = "each @xs as @x { draw circle([@x,0],1); }";
    let data = r#"{"vars":{"xs":[1,2]}}"#;
    let a = put(src);
    let b = put(data);
    let traced = hxs_compile_traced_with_data(a, src.len(), b, data.len());
    let missing = hxs_compile(a, src.len());
    let invalid = hxs_compile(a, src.len() + 1);
    hxs_free(a, src.len());
    hxs_free(b, data.len());
    assert!(take(invalid).contains("Invalid source buffer"));
    assert!(take(missing).contains("Unknown name"));
    let result = take(traced);
    assert!(result.contains("data-hxs-each-copy") && result.contains("plain_svg"));
    assert!(hxs_alloc(0).is_null());
    assert!(hxs_alloc(usize::MAX).is_null());
    assert!(BUFFERS.with_borrow(Vec::is_empty));
}

#[test]
fn project_files_require_names_and_text() {
    for data in [
        r#"{"files":{}}"#,
        r#"{"entry":1}"#,
        r#"{"entry":"a.hxs","files":{"lib.hxs":false}}"#,
        r#"{"entry":"a.hxs","files":[]}"#,
    ] {
        assert!(super::parse_data(data).is_err(), "{data}");
    }
}
