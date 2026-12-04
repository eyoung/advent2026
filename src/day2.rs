
static CYCLE: &str = "roygbv";

pub fn calculate_distance(instruction: &str) -> usize {
    let mut position = CYCLE.chars().cycle();
    position.next();

    let mut distance = 0;
    for instruction in instruction.chars() {
        let result = position.position(|char|{ char == instruction });
        if let Some(pos) = result {
            distance += pos + 1;
        }
    };
    distance
}

pub fn rearrange_for_max_distance(instruction: &str) -> String {
    let mut chars: Vec<char> = instruction.chars().collect();
    chars.sort_by(|left, right| {
        let left_pos = calculate_distance(&left.to_string());
        let right_pos = calculate_distance(&right.to_string());
        left_pos.cmp(&right_pos)
    });
    chars.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_instruction_roygbv_distance_is_11() {
        let distance = calculate_distance("roygbv");
        assert_eq!(11, distance);
    } 

    #[test]
    fn given_instruction_vbgyor_distance_is_30() {
        let distance = calculate_distance("vbgyor");
        assert_eq!(30, distance);
    } 

        #[test]
    fn given_instruction_vvvvvv_distance_is_35() {
        let distance = calculate_distance("vvvvvv");
        assert_eq!(35, distance);
    } 

    #[test]
    fn given_rybryb_is_rearranged_to_rrbbyy() {
        let rearranged = rearrange_for_max_distance("rybryb");
        assert_eq!("rrbbyy", rearranged);
    }

    #[test]
    fn given_groovyyoyo_total_distance_is_55() {
        let program = rearrange_for_max_distance("groovyyoyo");
        let distance = calculate_distance(&program);
        assert_eq!(55, distance);
    }
}