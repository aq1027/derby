use super::Feet;

pub fn calculate_points(distance: Feet, is_home_run: bool) -> u32 {
    let distance_points = (distance.value() / 4.0) as u32;
    distance_points + if is_home_run { 100 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::calculate_points;
    use crate::game::Feet;

    #[test]
    fn awards_distance_points_and_home_run_bonus() {
        assert_eq!(calculate_points(Feet::from_value(320.0), false), 80);
        assert_eq!(calculate_points(Feet::from_value(320.0), true), 180);
    }
}
