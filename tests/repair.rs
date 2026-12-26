use ternary_muse::*;

#[test]
fn every_generator_is_varied_and_seeded() {
    for make in [
        |s| PatternGenerator::new(s).generate(3000).unwrap(),
        |s| PatternGenerator::new(s).generate_symmetric(1500).unwrap(),
        |s| {
            let g = PatternGenerator::new(s);
            g.generate_weighted(3000, 1.0, 1.0, 1.0).unwrap()
        },
    ] {
        for seed in [0, 1, 2, 42] {
            let p = make(seed);
            for v in [-1i8, 0, 1] {
                let share = p.to_i8_vec().iter().filter(|&&x| x == v).count();
                assert!((850..1150).contains(&share), "{seed} {v} {share}");
            }
        }
        assert_ne!(make(1), make(2));
    }
}

#[test]
fn weights_are_followed() {
    let g = PatternGenerator::new(5);
    let p = g.generate_weighted(20000, 0.0, 1.0, 3.0).unwrap();
    let v = p.to_i8_vec();
    assert!(!v.contains(&-1));
    let zeros = v.iter().filter(|&&x| x == 0).count();
    assert!((4700..5300).contains(&zeros), "{zeros}");
    assert!(g.generate_weighted(3, -1.0, 1.0, 1.0).is_err());
    assert!(g.generate_weighted(3, f64::NAN, 1.0, 1.0).is_err());
}

#[test]
fn no_score_without_a_pattern_or_weights() {
    let empty = Pattern::new(vec![]);
    assert_eq!(
        AestheticScorer::default().score(&empty),
        Err(MuseError::Empty)
    );
    let p = Pattern::new(vec![Ternary::Zero]);
    assert!(AestheticScorer::new(f64::NAN, 1.0, 1.0).score(&p).is_err());
    assert!(MutationEngine::new(f64::NAN).is_err());
}

#[test]
fn huge_requests_are_refused_not_run() {
    let muse = Muse::new(1, 0.5).unwrap();
    assert!(muse.generator.generate(usize::MAX).is_err());
    assert!(muse.create_and_evolve(8, usize::MAX).is_err());
    let p = muse.generator.generate(3).unwrap();
    assert!(muse.variants(&p, usize::MAX).is_err());
    assert_eq!(StyleTransfer::overlay(&p, &p, usize::MAX), p);
}
