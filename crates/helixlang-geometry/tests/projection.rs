use helixlang_geometry::{
    P,
    geom::projection::{Camera, Object},
};

fn path(points: &[[f64; 3]]) -> Object {
    Object {
        points: points.to_vec(),
        closed: false,
        split: false,
    }
}

#[test]
fn clipping_preserves_input_indices_and_equal_depth_order() {
    let camera = Camera {
        perspective: true,
        distance: Some(10.),
        near: Some(2.),
        ..Camera::default()
    };
    let parts = camera
        .project(vec![
            path(&[[-2., 0., 0.], [0., 0., 10.], [2., 0., 0.]]),
            path(&[[0., 0., 9.]]),
            path(&[[1., 0., 0.]]),
            path(&[[2., 0., 0.]]),
        ])
        .unwrap();
    assert_eq!(
        parts.iter().map(|p| p.source).collect::<Vec<_>>(),
        [2, 3, 0, 0]
    );
    assert_eq!(parts[2].points, [P::new(-2., 0.), P::new(-2., 0.)]);
    assert_eq!(parts[3].points, [P::new(2., 0.), P::new(2., 0.)]);
}

#[test]
fn only_splittable_faces_can_introduce_a_closing_edge() {
    let face = |z: f64| Object {
        points: vec![[-2., -1., -z], [2., -1., z], [2., 1., z], [-2., 1., -z]],
        closed: true,
        split: true,
    };
    for split in [true, false] {
        let mut a = face(1.);
        a.split = split;
        let parts = Camera::default().project(vec![a, face(0.)]).unwrap();
        let indices = parts.iter().map(|p| p.source).collect::<Vec<_>>();
        assert_eq!(indices, if split { vec![0, 1, 0] } else { vec![0, 1] });
    }
}

#[test]
fn invalid_geometry_and_overflow_are_rejected() {
    for object in [
        path(&[]),
        path(&[[f64::MAX, 0., 0.]]),
        Object {
            closed: true,
            ..path(&[[0.; 3]])
        },
    ] {
        assert!(Camera::default().project(vec![object]).is_err());
    }
}

#[test]
fn nonfinite_views_cannot_disappear_behind_the_near_plane() {
    let camera = Camera {
        view: [f64::NAN, 0., 0.],
        perspective: true,
        ..Camera::default()
    };
    assert!(camera.project(vec![path(&[[1., 0., 0.]])]).is_err());
}
