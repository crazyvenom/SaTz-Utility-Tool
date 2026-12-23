//! Pure calculations shared by monitoring, benchmarking and action review.
#[derive(Clone, Copy)]
pub struct Times {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

pub fn cpu(before: Times, now: Times) -> Option<f64> {
    // GetSystemTimes includes idle time in kernel time.
    let total = now.kernel.checked_sub(before.kernel)?
        .checked_add(now.user.checked_sub(before.user)?)?;
    let busy = total.checked_sub(now.idle.checked_sub(before.idle)?)?;
    (total > 0).then(|| 100.0 * busy as f64 / total as f64)
}

#[derive(Default)]
pub struct Session {
    count: u64,
    sum: f64,
    peak: f64,
}

impl Session {
    pub fn push(&mut self, load: f64) {
        if (0.0..=100.0).contains(&load) {
            self.count += 1;
            self.sum += load;
            self.peak = self.peak.max(load);
        }
    }

    pub fn summary(&self) -> String {
        if self.count == 0 {
            return "No valid CPU samples".into();
        }
        format!("{} samples    Avg {:.1}%    Peak {:.1}%", self.count,
                self.sum / self.count as f64, self.peak)
    }
}

#[derive(Debug)]
pub struct Frames {
    pub fps: f64,
    pub low_one: Option<f64>,
    pub low_point_one: Option<f64>,
    pub over_budget: usize,
}

pub fn summarize(ms: &[f64], target: f64) -> Option<Frames> {
    if ms.is_empty() || !target.is_finite() || target <= 0.0
        || ms.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return None;
    }
    let mut slowest = ms.to_vec();
    slowest.sort_by(|a,b| b.total_cmp(a));
    let rate = |n: usize| 1000.0 * n as f64 / slowest[..n].iter().sum::<f64>();
    let low = |div: usize| (ms.len() >= div).then(|| rate(ms.len().div_ceil(div)));
    Some(Frames {
        fps: rate(ms.len()),
        low_one: low(100),
        low_point_one: low(1000),
        over_budget: ms.iter().filter(|v| **v > 1000.0 / target).count(),
    })
}

#[derive(Debug, PartialEq)]
pub enum Decision { Protect, Review, RequestGracefulClose }
pub fn review_process(verified: bool, protected: bool, approved: bool) -> Decision {
    match (verified, protected, approved) {
        (false, _, _) | (_, true, _) => Decision::Protect,
        (_, _, false) => Decision::Review,
        _ => Decision::RequestGracefulClose,
    }
}

#[derive(Debug, PartialEq)]
pub enum Undo { AlreadyRestored, Restore, Conflict }
pub fn reconcile<T: Eq>(old: &T, applied: &T, current: &T) -> Undo {
    if current == old { Undo::AlreadyRestored }
    else if current == applied { Undo::Restore }
    else { Undo::Conflict }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deltas() {
        let a = Times { idle: 2, kernel: 3, user: 1 };
        let b = Times { idle: 8, kernel: 10, user: 4 };
        assert_eq!(cpu(a,b), Some(40.0));
        assert_eq!(cpu(a,a), None);
        assert_eq!(cpu(b,a), None);
    }
    #[test]
    fn tails_and_invalid_frames() {
        let mut x = vec![2.5; 1000];
        x[5] = 10.0;
        let report = summarize(&x, 400.0).unwrap();
        assert_eq!(report.over_budget, 1);
        assert_eq!(report.low_point_one, Some(100.0));
        assert_eq!(report.low_one, Some(10000.0/32.5));
        assert!(summarize(&[0.0], 120.0).is_none());
        assert!(summarize(&[f64::NAN], 120.0).is_none());
        assert!(summarize(&x[..999], 120.0).unwrap().low_point_one.is_none());
    }
    #[test]
    fn protection_overrides_approval() {
        assert_eq!(review_process(true,true,true), Decision::Protect);
        assert_eq!(review_process(false,false,true), Decision::Protect);
        assert_eq!(review_process(true,false,true), Decision::RequestGracefulClose);
    }
    #[test]
    fn external_change_is_preserved() {
        assert_eq!(reconcile(&1,&2,&3), Undo::Conflict);
        assert_eq!(reconcile(&1,&2,&2), Undo::Restore);
        assert_eq!(reconcile(&1,&2,&1), Undo::AlreadyRestored);
    }
    #[test]
    fn session_skips_missing_values() {
        let mut s = Session::default();
        for sample in [20., 40., f64::NAN] { s.push(sample); }
        assert_eq!(s.summary(),"2 samples    Avg 30.0%    Peak 40.0%");
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    #[test]
    fn undo_is_idempotent() {
        assert_eq!(reconcile(&"balanced",&"performance",&"balanced"),Undo::AlreadyRestored);
    }
    #[test]
    fn emulator_budget_is_independent() {
        let result=summarize(&[8.,9.,8.],120.).unwrap();
        assert_eq!(result.over_budget,1);
        assert!(result.low_one.is_none());
    }
}
