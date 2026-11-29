//! Body-map outlines for the Home heatmap, front and back.
//!
//! Traced from `react-body-highlighter` (MIT, © 2020 GV79; see
//! `THIRD_PARTY.md`), with lateral-delt caps added by hand. Coordinates are in
//! its 100×200 SVG viewBox (the soleus points run a little past the bottom).
//! Where regions overlap, the earlier one wins.

use crate::domain::Muscle;

/// One filled polygon of the body map; `muscle` is `None` for neutral body
/// parts (head, neck, knees, adductors).
#[derive(Debug)]
pub struct Region {
    pub muscle: Option<Muscle>,
    pub points: &'static [(f32, f32)],
}

#[rustfmt::skip]
pub const FRONT: &[Region] = &[
    Region { muscle: Some(Muscle::Chest), points: &[(51.84, 41.63), (51.02, 55.10), (57.96, 57.96), (67.76, 55.51), (70.61, 47.35), (62.04, 41.63)] }, // chest
    Region { muscle: Some(Muscle::Chest), points: &[(29.80, 46.53), (31.43, 55.51), (40.82, 57.96), (48.16, 55.10), (47.76, 42.04), (37.55, 42.04)] }, // chest
    Region { muscle: Some(Muscle::Abs), points: &[(68.57, 63.27), (67.35, 57.14), (58.78, 59.59), (60.00, 64.08), (60.41, 83.27), (65.71, 78.78), (66.53, 69.80)] }, // obliques
    Region { muscle: Some(Muscle::Abs), points: &[(33.88, 78.37), (33.06, 71.84), (31.02, 63.27), (32.24, 57.14), (40.82, 59.18), (39.18, 63.27), (39.18, 83.67)] }, // obliques
    Region { muscle: Some(Muscle::Abs), points: &[(56.33, 59.18), (57.96, 64.08), (58.37, 77.96), (58.37, 92.65), (56.33, 98.37), (55.10, 104.08), (51.43, 107.76), (51.02, 84.49), (50.61, 67.35), (51.02, 57.14)] }, // abs
    Region { muscle: Some(Muscle::Abs), points: &[(43.67, 58.78), (48.57, 57.14), (48.98, 67.35), (48.57, 84.49), (48.16, 107.35), (44.49, 103.67), (40.82, 91.43), (40.82, 78.37), (41.22, 64.49)] }, // abs
    Region { muscle: Some(Muscle::Biceps), points: &[(16.73, 68.16), (17.96, 71.43), (22.86, 66.12), (28.98, 53.88), (27.76, 49.39), (20.41, 55.92)] }, // biceps
    Region { muscle: Some(Muscle::Biceps), points: &[(71.43, 49.39), (70.20, 54.69), (76.33, 66.12), (81.63, 71.84), (82.86, 68.98), (78.78, 55.51)] }, // biceps
    Region { muscle: Some(Muscle::Triceps), points: &[(69.39, 55.51), (69.39, 61.63), (75.92, 72.65), (77.55, 70.20), (75.51, 67.35)] }, // triceps
    Region { muscle: Some(Muscle::Triceps), points: &[(22.45, 69.39), (29.80, 55.51), (29.80, 60.82), (22.86, 73.06)] }, // triceps
    Region { muscle: None, points: &[(55.51, 23.67), (50.61, 33.47), (50.61, 39.18), (61.63, 40.00), (70.61, 44.90), (69.39, 36.73), (63.27, 35.10), (58.37, 30.61)] }, // neck
    Region { muscle: None, points: &[(28.98, 44.90), (30.20, 37.14), (36.33, 35.10), (41.22, 30.20), (44.49, 24.49), (48.98, 33.88), (48.57, 39.18), (37.96, 39.59)] }, // neck
    Region { muscle: Some(Muscle::LateralDelts), points: &[(74.29, 37.14), (75.92, 37.96), (79.18, 41.22), (79.59, 47.76), (78.37, 53.06), (75.10, 49.80), (74.69, 42.86)] }, // lateral_deltoid (added)
    Region { muscle: Some(Muscle::LateralDelts), points: &[(25.71, 37.14), (24.49, 37.14), (20.41, 40.82), (20.00, 47.76), (21.22, 53.06), (24.90, 49.80), (25.31, 42.86)] }, // lateral_deltoid (added)
    Region { muscle: Some(Muscle::FrontDelts), points: &[(78.37, 53.06), (79.59, 47.76), (79.18, 41.22), (75.92, 37.96), (71.02, 36.33), (72.24, 42.86), (71.43, 47.35)] }, // front_deltoids
    Region { muscle: Some(Muscle::FrontDelts), points: &[(28.16, 47.35), (21.22, 53.06), (20.00, 47.76), (20.41, 40.82), (24.49, 37.14), (28.57, 37.14), (26.94, 43.27)] }, // front_deltoids
    Region { muscle: None, points: &[(42.45, 2.86), (40.00, 11.84), (42.04, 19.59), (46.12, 23.27), (49.80, 25.31), (54.69, 22.45), (57.55, 19.18), (59.18, 10.20), (57.14, 2.45), (49.80, 0.00)] }, // head
    Region { muscle: None, points: &[(52.65, 110.20), (54.29, 124.90), (60.00, 110.20), (62.04, 100.00), (64.90, 94.29), (60.00, 92.65), (56.73, 104.49)] }, // abductors
    Region { muscle: None, points: &[(47.76, 110.61), (44.90, 125.31), (42.04, 115.92), (40.41, 113.06), (39.59, 107.35), (37.96, 102.45), (34.69, 93.88), (39.59, 92.24), (41.63, 99.18), (43.67, 105.31)] }, // abductors
    Region { muscle: Some(Muscle::Quads), points: &[(34.69, 98.78), (37.14, 108.16), (37.14, 127.76), (34.29, 137.14), (31.02, 132.65), (29.39, 120.00), (28.16, 111.43), (29.39, 100.82), (32.24, 94.69)] }, // quadriceps
    Region { muscle: Some(Muscle::Quads), points: &[(63.27, 105.71), (64.49, 100.00), (66.94, 94.69), (70.20, 101.22), (71.02, 111.84), (68.16, 133.06), (65.31, 137.55), (62.45, 128.57), (62.04, 111.43)] }, // quadriceps
    Region { muscle: Some(Muscle::Quads), points: &[(38.78, 129.39), (38.37, 112.24), (41.22, 118.37), (44.49, 129.39), (42.86, 135.10), (40.00, 146.12), (36.33, 146.53), (35.51, 140.00)] }, // quadriceps
    Region { muscle: Some(Muscle::Quads), points: &[(59.59, 145.71), (55.51, 128.98), (60.82, 113.88), (61.22, 130.20), (64.08, 139.59), (62.86, 146.53)] }, // quadriceps
    Region { muscle: Some(Muscle::Quads), points: &[(32.65, 138.37), (26.53, 145.71), (25.71, 136.73), (25.71, 127.35), (26.94, 114.29), (29.39, 133.47)] }, // quadriceps
    Region { muscle: Some(Muscle::Quads), points: &[(71.84, 113.06), (73.88, 124.08), (73.88, 140.41), (72.65, 145.71), (66.53, 138.37), (70.20, 133.47)] }, // quadriceps
    Region { muscle: None, points: &[(33.88, 140.00), (34.69, 143.27), (35.51, 147.35), (36.33, 151.02), (35.10, 156.73), (29.80, 156.73), (27.35, 152.65), (27.35, 147.35), (30.20, 144.08)] }, // knees
    Region { muscle: None, points: &[(65.71, 140.00), (72.24, 147.76), (72.24, 152.24), (69.80, 157.14), (64.90, 156.73), (62.86, 151.02)] }, // knees
    Region { muscle: Some(Muscle::Calves), points: &[(71.43, 160.41), (73.47, 153.47), (76.73, 161.22), (79.59, 167.76), (78.37, 187.76), (79.59, 195.51), (74.69, 195.51)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(24.90, 194.69), (27.76, 164.90), (28.16, 160.41), (26.12, 154.29), (24.90, 157.55), (22.45, 161.63), (20.82, 167.76), (22.04, 188.16), (20.82, 195.51)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(72.65, 195.10), (69.80, 159.18), (65.31, 158.37), (64.08, 162.45), (64.08, 165.31), (65.71, 177.14)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(35.51, 158.37), (35.92, 162.45), (35.92, 166.94), (35.10, 172.24), (35.10, 176.73), (32.24, 182.04), (30.61, 187.35), (26.94, 194.69), (27.35, 187.76), (28.16, 180.41), (28.57, 175.51), (28.98, 169.80), (29.80, 164.08), (30.20, 158.78)] }, // calves
    Region { muscle: Some(Muscle::Forearms), points: &[(6.12, 88.57), (10.20, 75.10), (14.69, 70.20), (16.33, 74.29), (19.18, 73.47), (4.49, 97.55), (0.00, 100.00)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(84.49, 69.80), (83.27, 73.47), (80.00, 73.06), (95.10, 98.37), (100.00, 100.41), (93.47, 89.39), (89.80, 76.33)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(77.55, 72.24), (77.55, 77.55), (80.41, 84.08), (85.31, 89.80), (92.24, 101.22), (94.69, 99.59)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(6.94, 101.22), (13.47, 90.61), (18.78, 84.08), (21.63, 77.14), (21.22, 71.84), (4.90, 98.78)] }, // forearm
];

#[rustfmt::skip]
pub const BACK: &[Region] = &[
    Region { muscle: None, points: &[(50.64, 0.00), (45.96, 0.85), (40.85, 5.53), (40.43, 12.77), (45.11, 20.00), (55.74, 20.00), (59.15, 13.62), (59.57, 4.68), (55.74, 1.28)] }, // head
    Region { muscle: Some(Muscle::UpperBack), points: &[(44.68, 21.70), (47.66, 21.70), (47.23, 38.30), (47.66, 64.68), (38.30, 53.19), (35.32, 40.85), (31.06, 36.60), (39.15, 33.19), (43.83, 27.23)] }, // trapezius
    Region { muscle: Some(Muscle::UpperBack), points: &[(52.34, 21.70), (55.74, 21.70), (56.60, 27.23), (60.85, 32.77), (68.94, 36.60), (64.68, 40.43), (61.70, 53.19), (52.34, 64.68), (53.19, 38.30)] }, // trapezius
    Region { muscle: Some(Muscle::LateralDelts), points: &[(22.98, 39.15), (17.45, 44.26), (18.30, 53.62), (20.43, 50.64), (21.28, 44.68)] }, // lateral_deltoid (added)
    Region { muscle: Some(Muscle::LateralDelts), points: &[(78.30, 39.57), (82.55, 44.68), (81.70, 53.62), (79.57, 50.64), (78.72, 44.68)] }, // lateral_deltoid (added)
    Region { muscle: Some(Muscle::RearDelts), points: &[(29.36, 37.02), (22.98, 39.15), (17.45, 44.26), (18.30, 53.62), (24.26, 49.36), (27.23, 46.38)] }, // back_deltoids
    Region { muscle: Some(Muscle::RearDelts), points: &[(71.06, 37.02), (78.30, 39.57), (82.55, 44.68), (81.70, 53.62), (74.89, 48.94), (72.34, 45.11)] }, // back_deltoids
    Region { muscle: Some(Muscle::Lats), points: &[(31.06, 38.72), (28.09, 48.94), (28.51, 55.32), (34.04, 75.32), (47.23, 71.06), (47.23, 66.38), (36.60, 54.04), (33.62, 41.28)] }, // upper_back
    Region { muscle: Some(Muscle::Lats), points: &[(68.94, 38.72), (71.91, 49.36), (71.49, 56.17), (65.96, 75.32), (52.77, 71.06), (52.77, 66.38), (63.40, 54.47), (66.38, 41.70)] }, // upper_back
    Region { muscle: Some(Muscle::Triceps), points: &[(26.81, 49.79), (17.87, 55.74), (14.47, 72.34), (16.60, 81.70), (21.70, 63.83), (26.81, 55.74)] }, // triceps
    Region { muscle: Some(Muscle::Triceps), points: &[(73.62, 50.21), (82.13, 55.74), (85.96, 73.19), (83.40, 82.13), (77.87, 62.98), (73.19, 55.74)] }, // triceps
    Region { muscle: Some(Muscle::Triceps), points: &[(26.81, 58.30), (26.81, 68.51), (22.98, 75.32), (19.15, 77.45), (22.55, 65.53)] }, // triceps
    Region { muscle: Some(Muscle::Triceps), points: &[(72.77, 58.30), (77.02, 64.68), (80.43, 77.45), (76.60, 75.32), (72.77, 68.94)] }, // triceps
    Region { muscle: Some(Muscle::LowerBack), points: &[(47.66, 72.77), (34.47, 77.02), (35.32, 83.40), (49.36, 102.13), (46.81, 82.98)] }, // lower_back
    Region { muscle: Some(Muscle::LowerBack), points: &[(52.34, 72.77), (65.53, 77.02), (64.68, 83.40), (50.64, 102.13), (53.19, 83.83)] }, // lower_back
    Region { muscle: Some(Muscle::Forearms), points: &[(86.38, 75.74), (91.06, 83.40), (93.19, 94.04), (100.00, 106.38), (96.17, 104.26), (88.09, 89.36), (84.26, 83.83)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(13.62, 75.74), (8.94, 83.83), (6.81, 93.62), (0.00, 106.38), (3.83, 104.26), (12.34, 88.51), (15.74, 82.98)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(81.28, 79.57), (77.45, 77.87), (79.15, 84.68), (91.06, 103.83), (93.19, 108.94), (94.47, 104.68)] }, // forearm
    Region { muscle: Some(Muscle::Forearms), points: &[(18.72, 79.57), (22.13, 77.87), (20.85, 84.26), (9.36, 102.98), (6.81, 108.51), (5.11, 104.68)] }, // forearm
    Region { muscle: Some(Muscle::Glutes), points: &[(44.68, 99.57), (30.21, 108.51), (29.79, 118.72), (31.49, 125.96), (47.23, 121.28), (49.36, 114.89)] }, // gluteal
    Region { muscle: Some(Muscle::Glutes), points: &[(55.32, 99.15), (51.06, 114.47), (52.34, 120.85), (68.09, 125.96), (69.79, 119.15), (69.36, 108.51)] }, // gluteal
    Region { muscle: None, points: &[(48.09, 122.98), (44.68, 122.98), (41.28, 125.53), (45.11, 144.26), (48.51, 135.74), (48.94, 129.36)] }, // abductor
    Region { muscle: None, points: &[(51.91, 122.55), (55.74, 123.40), (59.15, 125.96), (54.89, 144.26), (51.91, 136.17), (51.06, 129.36)] }, // abductor
    Region { muscle: Some(Muscle::Hamstrings), points: &[(28.94, 122.13), (31.06, 129.36), (36.60, 125.96), (35.32, 135.32), (34.47, 150.21), (29.36, 158.30), (28.94, 146.81), (27.66, 141.28), (27.23, 131.49)] }, // hamstring
    Region { muscle: Some(Muscle::Hamstrings), points: &[(71.49, 121.70), (69.36, 128.94), (63.83, 125.96), (65.53, 136.60), (66.38, 150.21), (71.06, 158.30), (71.49, 147.66), (72.77, 142.13), (73.62, 131.91)] }, // hamstring
    Region { muscle: Some(Muscle::Hamstrings), points: &[(38.72, 125.53), (44.26, 145.96), (40.43, 166.81), (36.17, 152.77), (37.02, 135.32)] }, // hamstring
    Region { muscle: Some(Muscle::Hamstrings), points: &[(61.70, 125.53), (63.40, 136.17), (64.26, 153.19), (60.00, 166.81), (56.17, 146.38)] }, // hamstring
    Region { muscle: None, points: &[(34.47, 153.19), (31.06, 159.15), (33.62, 166.38), (37.45, 162.55)] }, // knees
    Region { muscle: None, points: &[(66.38, 153.62), (62.98, 162.98), (66.81, 166.38), (69.36, 159.15)] }, // knees
    Region { muscle: Some(Muscle::Calves), points: &[(29.36, 160.43), (28.51, 167.23), (24.68, 179.57), (23.83, 192.77), (25.53, 197.02), (28.51, 193.19), (29.79, 180.00), (31.91, 171.06), (31.91, 166.81)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(37.45, 165.11), (35.32, 167.66), (33.19, 171.91), (31.06, 180.43), (30.21, 191.91), (34.04, 200.00), (38.72, 190.64), (39.15, 168.94)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(62.98, 165.11), (61.28, 168.51), (61.70, 190.64), (66.38, 199.57), (70.64, 191.91), (68.94, 179.57), (66.81, 170.21)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(70.64, 160.43), (72.34, 168.51), (75.74, 179.15), (76.60, 192.77), (74.47, 196.60), (72.34, 193.62), (70.64, 179.57), (68.09, 168.09)] }, // calves
    Region { muscle: Some(Muscle::Calves), points: &[(28.51, 195.74), (30.21, 195.74), (33.62, 201.70), (30.64, 220.00), (28.51, 213.62), (26.81, 198.30)] }, // left_soleus
    Region { muscle: Some(Muscle::Calves), points: &[(69.79, 195.74), (71.91, 195.74), (73.62, 198.30), (71.91, 213.19), (70.21, 219.57), (67.23, 202.13)] }, // right_soleus
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_muscle_is_drawn() {
        for m in Muscle::ALL {
            assert!(
                FRONT.iter().chain(BACK).any(|r| r.muscle == Some(m)),
                "{m:?} has no region in FRONT or BACK"
            );
        }
    }

    #[test]
    fn polygons_are_valid() {
        for (i, r) in FRONT.iter().chain(BACK).enumerate() {
            assert!(
                r.points.len() >= 3,
                "region {i} has {} points",
                r.points.len()
            );
            for &(x, y) in r.points {
                assert!(
                    (0.0..=100.0).contains(&x),
                    "region {i}: x {x} outside viewBox"
                );
                // The library's soleus shapes run to y = 220.
                assert!(
                    (0.0..=220.0).contains(&y),
                    "region {i}: y {y} outside viewBox"
                );
            }
        }
    }
}
