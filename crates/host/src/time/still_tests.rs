//! The clock that stands still (a `wasm32-unknown-unknown` build without `js`), checked natively:
//! reading it never moves it, deadlines ahead stay ahead, and nothing panics at its ends.

use std::time::Duration;

use super::still::{Instant, SystemTime, UNIX_EPOCH};

#[test]
fn the_clock_does_not_move_between_readings() {
    let first = Instant::now();
    assert_eq!(Instant::now(), first);
    assert!(first.elapsed().is_zero());
    assert_eq!(SystemTime::now(), UNIX_EPOCH);
    assert_eq!(UNIX_EPOCH.elapsed(), Ok(Duration::ZERO));
}

#[test]
fn a_deadline_ahead_stays_ahead() {
    let wait = Duration::from_secs(5);
    let deadline = Instant::now().checked_add(wait).expect("in range");
    assert_eq!(deadline.saturating_duration_since(Instant::now()), wait);
    assert!(deadline > Instant::now());
    assert!(deadline.elapsed().is_zero());
    assert_eq!(deadline - Instant::now(), wait);
}

#[test]
fn moved_instants_keep_their_distance() {
    let now = Instant::now();
    let later = now + Duration::from_millis(30);
    assert_eq!(later.duration_since(now), Duration::from_millis(30));
    assert_eq!(later.checked_duration_since(now), Some(Duration::from_millis(30)));
    assert_eq!(now.checked_duration_since(later), None);
    assert!(now.duration_since(later).is_zero());
    assert_eq!(later.checked_sub(Duration::from_millis(30)), Some(now));
    assert_eq!(later - Duration::from_millis(30), now);
    let mut moved = now;
    moved += Duration::from_millis(30);
    moved -= Duration::from_millis(10);
    assert!(moved > now && moved < later);
    assert!(later.elapsed().is_zero());
}

#[test]
fn the_ends_of_the_range_refuse_or_saturate_without_a_panic() {
    let now = Instant::now();
    assert_eq!(now.checked_sub(Duration::from_nanos(1)), None);
    assert_eq!(now - Duration::from_secs(1), now);
    let far = now + Duration::MAX;
    assert_eq!(far.checked_add(Duration::from_nanos(1)), None);
    assert_eq!(far + Duration::from_secs(1), far);
    assert_eq!(UNIX_EPOCH.checked_sub(Duration::from_nanos(1)), None);
    assert_eq!(UNIX_EPOCH - Duration::from_secs(1), UNIX_EPOCH);
    let latest = UNIX_EPOCH + Duration::MAX;
    assert_eq!(latest.checked_add(Duration::from_nanos(1)), None);
}

#[test]
fn a_wall_time_after_the_epoch_is_ahead_of_now() {
    let ahead = UNIX_EPOCH.checked_add(Duration::from_secs(60)).expect("in range");
    assert_eq!(ahead.duration_since(UNIX_EPOCH), Ok(Duration::from_secs(60)));
    let error = UNIX_EPOCH.duration_since(ahead).expect_err("the epoch is earlier");
    assert_eq!(error.duration(), Duration::from_secs(60));
    assert!(!error.to_string().is_empty());
    assert_eq!(ahead.elapsed().map_err(|e| e.duration()), Err(Duration::from_secs(60)));
}
