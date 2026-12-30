//! Stable resolution for optional scenery candidates near chunk boundaries.
use crate::geography::Point;

const MAX_CLEARANCE: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Vegetation,
    Verge,
}

#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub id: u64,
    pub point: Point,
    pub group: Group,
    pub clearance: f64,
    pub priority: u8,
}

/// Keep local priority winners. Decisions use only nearby world-space
/// candidates, so chunk order and candidate iteration order cannot affect them.
pub fn resolve_spacing(candidates: &[Candidate]) -> Vec<(Group, u64)> {
    let mut ordered: Vec<_> = candidates.iter().copied().collect();
    ordered.sort_by(|a, b| {
        a.point
            .x
            .total_cmp(&b.point.x)
            .then_with(|| a.point.z.total_cmp(&b.point.z))
            .then_with(|| (a.group, a.priority, a.id).cmp(&(b.group, b.priority, b.id)))
    });

    let mut accepted = Vec::with_capacity(ordered.len());
    for (index, candidate) in ordered.iter().copied().enumerate() {
        let start =
            ordered.partition_point(|other| other.point.x < candidate.point.x - MAX_CLEARANCE);
        let end =
            ordered.partition_point(|other| other.point.x <= candidate.point.x + MAX_CLEARANCE);
        let outranked = ordered[start..end]
            .iter()
            .enumerate()
            .any(|(offset, other)| {
                let other_index = start + offset;
                if other_index == index || other.group != candidate.group {
                    return false;
                }
                let minimum = (candidate.clearance + other.clearance) * 0.5;
                let overlaps = (candidate.point.x - other.point.x).powi(2)
                    + (candidate.point.z - other.point.z).powi(2)
                    < minimum * minimum;
                overlaps && (other.priority, other.id) < (candidate.priority, candidate.id)
            });
        if !outranked {
            accepted.push((candidate.group, candidate.id));
        }
    }
    accepted.sort_unstable();
    accepted.dedup();
    accepted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: u64, x: f64, z: f64, group: Group, priority: u8) -> Candidate {
        Candidate {
            id,
            point: Point { x, z },
            group,
            clearance: 2.0,
            priority,
        }
    }

    #[test]
    fn spacing_is_stable_across_chunk_edges_and_input_order() {
        let candidates = [
            candidate(9, 768.8, 24.0, Group::Vegetation, 1),
            candidate(3, 767.4, 24.0, Group::Vegetation, 1),
            candidate(5, 768.0, 27.0, Group::Vegetation, 1),
        ];
        assert_eq!(
            resolve_spacing(&candidates),
            vec![(Group::Vegetation, 3), (Group::Vegetation, 5)]
        );
        let shuffled = [candidates[2], candidates[0], candidates[1]];
        assert_eq!(
            resolve_spacing(&shuffled),
            vec![(Group::Vegetation, 3), (Group::Vegetation, 5)]
        );
    }

    #[test]
    fn duplicate_cross_chunk_identity_is_emitted_once() {
        let left = Candidate {
            id: 77,
            point: Point { x: 767.9, z: 24.0 },
            group: Group::Vegetation,
            clearance: 2.0,
            priority: 1,
        };
        let right = Candidate {
            point: Point {
                x: 768.1,
                ..left.point
            },
            ..left
        };
        assert_eq!(
            resolve_spacing(&[left, right]),
            vec![(Group::Vegetation, 77)]
        );
    }

    #[test]
    fn priority_wins_conflicts_and_groups_resolve_independently() {
        let candidates = [
            candidate(2, 0.0, 0.0, Group::Vegetation, 2),
            candidate(1, 0.0, 0.0, Group::Vegetation, 0),
            candidate(3, 0.0, 0.0, Group::Verge, 0),
        ];
        assert_eq!(
            resolve_spacing(&candidates),
            vec![(Group::Vegetation, 1), (Group::Verge, 3)]
        );
    }
}
