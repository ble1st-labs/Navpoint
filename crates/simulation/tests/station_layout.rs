use navpoint_simulation::*;

#[test]
fn the_station_data_of_every_dock_is_consistent() {
    for kind in DockKind::ALL {
        let spec = kind.spec();
        assert!(!spec.hull.is_empty(), "{kind:?}");
        for b in spec.hull {
            assert!(b.min.cmplt(b.max).all(), "{kind:?} {b:?}");
        }
        for emitter in spec.emitters {
            assert!(
                emitter.facing.is_normalized(),
                "{kind:?} {:?}",
                emitter.facing
            );
        }
        for berth in spec.berths {
            assert!(
                berth.door.is_none_or(|door| door < MAX_DOORS),
                "{kind:?} {}",
                berth.name
            );
        }
        // Both lanes of a gate share its doors.
        for gate in spec.gates {
            let behind = spec.berths.iter().filter(|b| b.door == Some(gate.door));
            assert_eq!(behind.count(), 2, "{kind:?}");
        }
        for quay in spec.quays {
            assert!((quay.x1 - quay.x0).abs() >= 150.0, "{kind:?} {}", quay.name);
        }
        if let Some(terminal) = spec.terminal {
            assert!(!terminal.cells.is_empty(), "{kind:?}");
            assert!((1..=4).contains(&terminal.emitters), "{kind:?}");
        }
    }
}
