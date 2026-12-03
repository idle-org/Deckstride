use deckstride::{
    output::{HostState, coalesce},
    tools::{MAX_MARKS, Mark, MarkKind, Overlay, Toolbox, screen_to_page},
};
use egui::{Pos2, Rect, Vec2};

#[test]
fn overlay_input_is_bounded_and_normalized() {
    let marks = (0..MAX_MARKS + 10)
        .map(|_| Mark {
            kind: MarkKind::Arrow,
            from: [-1., 0.25],
            to: [2., 0.75],
            color: [255, 0, 0],
            width: 500.,
        })
        .collect();
    let overlay = Overlay {
        pointer: Some([f32::NAN, 0.]),
        pointer_size: f32::INFINITY,
        marks,
        ..Default::default()
    }
    .normalized();
    assert_eq!(overlay.marks.len(), MAX_MARKS);
    assert_eq!(overlay.marks[0].from, [0., 0.25]);
    assert_eq!(overlay.marks[0].to, [1., 0.75]);
    assert_eq!(overlay.marks[0].width, 48.);
    assert_eq!(overlay.pointer, None);
    assert_eq!(overlay.pointer_size, 12.);
}

#[test]
fn toolbox_discards_oldest_mark_and_maps_visible_crop() {
    let mut tools = Toolbox::default();
    tools.select(deckstride::tools::Tool::Arrow);
    for index in 0..=MAX_MARKS {
        assert!(tools.begin_mark([index as f32 / 100., 0.5]));
        tools.end_mark();
    }
    assert_eq!(tools.overlay.marks.len(), MAX_MARKS);
    assert_eq!(tools.overlay.marks[0].from[0], 0.01);

    let target = Rect::from_min_size(Pos2::new(10., 20.), Vec2::new(200., 100.));
    let uv = Rect::from_min_max(Pos2::new(0.25, 0.25), Pos2::new(0.75, 0.75));
    assert_eq!(screen_to_page(target, uv, target.center()), [0.5, 0.5]);
}

#[test]
fn overlay_update_coalesces_without_losing_full_output_state() {
    let mut pending = Some(HostState {
        generation: 9,
        page: 3,
        sequence: 22,
        monitors: vec!["projector".into()],
        ..Default::default()
    });
    let overlay = Overlay {
        pointer: Some([0.2, 0.7]),
        pointer_size: 14.,
        ..Default::default()
    };
    coalesce(
        &mut pending,
        HostState {
            generation: 9,
            page: 3,
            overlay_only: true,
            overlay: overlay.clone(),
            ..Default::default()
        },
    );
    let pending = pending.unwrap();
    assert_eq!(pending.sequence, 22);
    assert_eq!(pending.monitors, vec!["projector"]);
    assert!(!pending.overlay_only);
    assert_eq!(pending.overlay, overlay.clone().normalized());

    let mut lightweight = Some(HostState {
        generation: 9,
        page: 3,
        overlay_only: true,
        overlay: overlay.clone(),
        ..Default::default()
    });
    coalesce(
        &mut lightweight,
        HostState {
            generation: 9,
            page: 3,
            zoom_only: true,
            zoom: deckstride::zoom::Sync {
                enabled: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let lightweight = lightweight.unwrap();
    assert!(lightweight.overlay_only && lightweight.zoom_only);
    assert_eq!(lightweight.overlay, overlay.normalized());
}

#[test]
fn toolbox_drags_undoes_and_clears_marks_per_tool() {
    use deckstride::tools::Tool;
    let mut tools = Toolbox::default();
    // Only Arrow and Highlighter draw marks.
    for tool in [Tool::Off, Tool::Pointer] {
        tools.select(tool);
        assert!(!tools.begin_mark([0.5, 0.5]));
    }
    assert!(!tools.update_mark([0.6, 0.6]), "no drag in progress");
    tools.select(Tool::Highlighter);
    assert!(tools.begin_mark([0.1, 0.1]));
    assert!(tools.update_mark([0.4, 0.2]));
    assert!(!tools.update_mark([0.4, 0.2]), "unchanged endpoint");
    assert!(
        !tools.update_mark([f32::NAN, 0.2]),
        "invalid points are ignored"
    );
    tools.end_mark();
    assert!(!tools.update_mark([0.9, 0.9]), "drag ended");
    let mark = &tools.overlay.marks[0];
    assert_eq!(
        (mark.kind, mark.from, mark.to),
        (MarkKind::Highlighter, [0.1, 0.1], [0.4, 0.2])
    );
    tools.select(Tool::Arrow);
    assert!(tools.begin_mark([0.2, 0.2]));
    assert!(
        tools.undo(),
        "undo cancels the drag and removes the newest mark"
    );
    assert!(!tools.update_mark([0.3, 0.3]));
    assert_eq!(tools.overlay.marks.len(), 1);
    assert!(tools.clear());
    assert_eq!(tools.overlay.marks, [] as [deckstride::tools::Mark; 0]);
    assert!(!tools.clear() && !tools.undo(), "nothing left to remove");
    tools.select(Tool::Pointer);
    assert!(tools.set_pointer(Some([0.5, 0.5])));
    assert!(tools.clear(), "clearing also hides the pointer");
    assert_eq!(tools.overlay.pointer, None);
}

#[test]
fn overlays_paint_visible_marks_and_pointer_only() {
    use deckstride::tools::{paint, paint_scaled, slide_paint_scale};
    let shapes = |overlay: &Overlay, uv: Rect, scale: f32| {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let target = Rect::from_min_size(Pos2::new(0., 0.), Vec2::new(400., 300.));
            if scale == 1. {
                paint(ui.painter(), target, uv, overlay);
            } else {
                paint_scaled(ui.painter(), target, uv, overlay, scale);
            }
        });
        output.shapes.len()
    };
    let full = Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.));
    let base = shapes(&Overlay::default(), full, 1.);
    let mark = |kind, from, to| Mark {
        kind,
        from,
        to,
        color: [200, 30, 30],
        width: 12.,
    };
    let overlay = Overlay {
        pointer: Some([0.5, 0.5]),
        marks: vec![
            // A long arrow is a shaft plus a filled head.
            mark(MarkKind::Arrow, [0.1, 0.1], [0.8, 0.6]),
            // Too short for a head: drawn as a plain segment.
            mark(MarkKind::Arrow, [0.3, 0.3], [0.3, 0.3]),
            mark(MarkKind::Highlighter, [0.1, 0.9], [0.9, 0.9]),
        ],
        ..Default::default()
    };
    // 2 + 1 + 1 mark shapes and the pointer's fill and ring.
    assert_eq!(shapes(&overlay, full, 1.) - base, 6);
    assert_eq!(shapes(&overlay, full, 0.5) - base, 6);
    // Zoomed to the top-left: only the short mark at (0.3, 0.3) lies fully inside.
    // Marks with an endpoint outside the crop and the centre pointer are skipped.
    let crop = Rect::from_min_max(Pos2::ZERO, Pos2::new(0.45, 0.45));
    assert_eq!(shapes(&overlay, crop, 1.) - base, 1);
    assert_eq!(
        slide_paint_scale(Rect::from_min_size(Pos2::ZERO, Vec2::new(1920., 1080.))),
        1.
    );
    assert_eq!(
        slide_paint_scale(Rect::NOTHING),
        1.,
        "degenerate targets fall back"
    );
}
