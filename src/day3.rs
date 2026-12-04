pub(crate) fn count_squares(map: &Map) -> usize {
    let mut count = 0;
    for (row_index, row) in map.rows.iter().enumerate()  {
        for (col_index,item) in row.iter().enumerate()  {
            if *item {
                count += find_corners(map, row_index, col_index);
            }
        }
    };
    count
}

fn find_corners(map: &Map, top_left_row_index: usize, top_left_col_index: usize) -> usize {
    let mut count = 0;
    for bottom_row_index in top_left_row_index + 1..map.rows.len() {
        let size = bottom_row_index - top_left_row_index;
        let right_col_index = top_left_col_index + size;
        if within_bounds(map, bottom_row_index, right_col_index)
            && within_bounds(map, top_left_row_index, right_col_index)
            && map.rows[bottom_row_index][top_left_col_index]
            && map.rows[bottom_row_index][right_col_index]
            && map.rows[top_left_row_index][right_col_index]
        {
            count += 1;
        }
    }
    count
}

fn within_bounds(map: &Map, row_index: usize, col_index: usize) -> bool {
    row_index < map.rows.len() && col_index < map.rows[row_index].len()
}

pub fn parse_input(input: &str) -> Map {
    let bools = input.lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect::<Vec<Vec<bool>>>();
    Map::new(bools)
}

#[derive(Debug, PartialEq)]
pub struct Map {
    rows: Vec<Vec<bool>>
}

impl Map {
    fn new(rows: Vec<Vec<bool>>) -> Self {
        Self { rows }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_simple_5x5_grid_four_corners_count_1() {
        let map = Map::new(vec![
            vec![true, false, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![true, false, false, false, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(1, result);
    }

    #[test]
    fn given_simple_5x5_grid_offset_corners_count_1() {
        let map = Map::new(vec![
            vec![false, true, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, true, false, false, true],
            vec![false, false, false, false, false],
        ]);
        let result = count_squares(&map);
        assert_eq!(1, result);
    }

    #[test]
    fn given_simple_5x5_grid_messy_corners_count_1() {
        let map = Map::new(vec![
            vec![true, false, true, true, true],
            vec![false, true, true, false, true],
            vec![true, true, false, true, true],
            vec![false, true, false, true, false],
            vec![false, true, true, false, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(1, result);
    }

    #[test]
    fn given_7x7_grid_map_counts_2() {
        let map = Map::new(vec![
            vec![true, false, false, false, true, false, false],
            vec![false, false, false, false, false, false, false],
            vec![false, false, true, false, false, false, true],
            vec![false, false, false, false, false, false, false],
            vec![true, false, false, false, true, false, false],
            vec![false, false, false, false, false, false, false],
            vec![false, false, true, false, false, false, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(2, result);
    }

    #[test]
    fn full_5x5_grid_counts_30() {
        let map = Map::new(vec![
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(30, result);
    }

    #[test]
    fn test_parse_input() {
        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let expected = Map::new(vec![
            vec![true, false, true, false, true],
            vec![false, false, false, false, false],
            vec![true, false, true, false, true],
            vec![false, false, false, false, false],
            vec![true, false, true, false, true],
        ]);

        assert_eq!(expected, parse_input(input));
    }

    #[test]
    fn can_detect_rotated_squares() {
        let map = Map::new(vec![
            vec![false, true, false],
            vec![true, false, true],
            vec![false, true, false],
        ]);
        let result = count_squares(&map);
        assert_eq!(1, result);
    }

}

