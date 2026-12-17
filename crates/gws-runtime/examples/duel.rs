use gws_runtime::Timeline;

// A lethal hit interrupts a pending attack in this game.
fn duel(starts: [u64; 2], order: [usize; 2]) -> [bool; 2] {
    let mut attacks = Timeline::default();
    for actor in order {
        attacks.schedule(starts[actor] + 300, actor).unwrap();
    }
    let mut alive = [true; 2];
    while let Some((_, actors)) = attacks.next_batch() {
        let before = alive;
        for actor in actors {
            if before[actor] {
                alive[1 - actor] = false;
            }
        }
    }
    alive
}

fn main() {
    for starts in [[1000, 1003], [1000, 1000]] {
        println!("starts = {starts:?}, survivors = {:?}", duel(starts, [0, 1]));
    }
}

#[test]
fn order_does_not_decide_the_winner() {
    for order in [[0, 1], [1, 0]] {
        assert_eq!(duel([1000, 1003], order), [true, false]);
        assert_eq!(duel([1000, 1000], order), [false, false]);
    }
}
