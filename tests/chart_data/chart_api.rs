use helixlang::chart::{Chart, Series};
#[test]
fn shared_series() {
    let data = [
        Series {
            label: "samples",
            marker: 'o',
            connect: false,
            points: &[(-1., 0.), (1., 1.)],
        },
        Series {
            label: "fit",
            marker: '+',
            connect: true,
            points: &[(-1., -1.), (1., 1.)],
        },
    ];
    let chart = Chart {
        series: &data,
        x: [-1., 1.],
        y: [-1., 1.],
        titles: ["time", "value"],
    };
    let fig = chart.figure(320., 180.).unwrap();
    let svg = helixlang::svg::to_svg(&fig);
    assert!(svg.find("o samples").unwrap() < svg.find("+ fit").unwrap());
    for label in ["time", "value", "samples", "fit", "-0.5", "0.5"] {
        assert!(svg.contains(label), "{label}");
    }
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    {
        assert!(helixlang::png::to_png(&fig, 1).is_ok());
        let opt = Default::default();
        let text = chart.terminal(&opt).unwrap();
        assert!(text.contains("o samples  + fit") && text.contains("-0.5"));
        assert_eq!(
            text,
            helixlang::terminal::series_chart(
                &data,
                chart.x,
                chart.y,
                chart.titles,
                &opt
            )
            .unwrap()
        );
    }
    assert!(chart.figure(0., 100.).is_err());
    let bad = Chart {
        x: [0., 1.],
        ..chart
    };
    assert!(bad.figure(300., 200.).is_err());
    #[cfg(feature = "png")]
    assert!(bad.terminal(&Default::default()).is_err());
}

#[test]
fn invalid_inputs() {
    for (label, x, v) in [
        ("", [0., 1.], 0.),
        ("a", [1., 1.], 1.),
        ("b", [0., 1.], f64::NAN),
        ("bad\nlabel", [0., 1.], 0.),
    ] {
        let chart = Chart {
            series: &[Series {
                label,
                marker: 'x',
                connect: false,
                points: &[(v, 0.)],
            }],
            x,
            y: [0., 1.],
            titles: ["", ""],
        };
        assert!(chart.figure(300., 200.).is_err());
        #[cfg(feature = "png")]
        assert!(chart.terminal(&Default::default()).is_err());
    }
}
