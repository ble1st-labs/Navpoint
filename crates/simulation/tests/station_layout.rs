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
        // Every lane of a gate is a bay with a door of its own, and every
        // station offers as many lanes as it shows bays.
        for (number, gate) in spec.gates.iter().enumerate() {
            assert_eq!(gate.door, 2 * number, "{kind:?}");
            for (lane, side) in [(0, 1.0), (1, -1.0)] {
                let door = Some(gate.door + lane);
                let mut behind = spec.berths.iter().filter(|b| b.door == door);
                let berth = behind.next().expect("a berth behind every door");
                assert!(behind.next().is_none(), "{kind:?}");
                assert_eq!(berth.rest.x, gate.centre.x + side * gate.lane, "{kind:?}");
            }
        }
        if kind != DockKind::Amboss {
            assert_eq!(spec.gates.len() * 2, usize::from(spec.bays), "{kind:?}");
            assert_eq!(spec.berths.len(), usize::from(spec.bays), "{kind:?}");
            assert_eq!(kind.bays(), usize::from(spec.bays), "{kind:?}");
        }
        // The painted numbers are the names, top row first.
        for (number, berth) in spec.berths.iter().enumerate() {
            assert_eq!(berth.name, format!("Bucht {}", number + 1), "{kind:?}");
        }
        // The pod bay of the salvage station has a door of its own.
        if kind == DockKind::Salvage {
            assert!(spec.berths.iter().all(|berth| berth.door != Some(POD_DOOR)));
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

/// The berth index is saved: the two lanes a station always had keep 0 and 1,
/// the quays follow, then the lanes of the further gates.
#[test]
fn berth_indices_of_the_first_lanes_and_the_quays_stay() {
    for kind in DockKind::ALL {
        let spec = kind.spec();
        let fixed: Vec<_> = (0..spec.berths.len())
            .map(|n| kind.fixed_index(n))
            .collect();
        let quays: Vec<_> = (0..spec.quays.len()).map(|n| kind.quay_index(n)).collect();
        for (number, &index) in fixed.iter().enumerate() {
            let berth = spec.berths[number];
            assert_eq!(kind.berth(index, berth.class), Some(berth), "{kind:?}");
            assert_eq!(kind.quay_number(index), None, "{kind:?}");
        }
        for (number, &index) in quays.iter().enumerate() {
            assert_eq!(index, spec.berths.len().min(2) + number, "{kind:?}");
            assert_eq!(kind.quay_number(index), Some(number), "{kind:?}");
        }
        let mut all: Vec<_> = fixed.into_iter().chain(quays).collect();
        all.sort_unstable();
        assert!(all.into_iter().eq(0..kind.berth_slots()), "{kind:?}");
    }
}
