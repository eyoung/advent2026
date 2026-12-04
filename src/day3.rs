pub(crate) fn count_squares(map: &Map) -> usize {
    let mut count = 0;
    for (row_index, row) in map.rows.iter().enumerate()  {
        for (col_index,item) in row.iter().enumerate()  {
            if *item {
                count += find_squares(map, row_index, col_index);
            }
        }
    };
    count
}

fn find_squares(map: &Map, row_index: usize, col_index: usize) -> usize {
    let mut count = 0;
    for side_cols in 1..map.rows.len() {
        for side_rows in 0..=col_index {
            if is_set(map, row_index + side_rows, col_index + side_cols)
                && is_set(map, row_index + side_cols + side_rows, col_index + side_cols - side_rows)
                && is_set(map, row_index + side_cols, col_index - side_rows)
            {
                count += 1;
            }
        }
    }
    count
}

fn is_set(map: &Map, row_index: usize, col_index: usize) -> bool {
    map.rows.get(row_index)
        .and_then(|row| row.get(col_index))
        .copied()
        .unwrap_or(false)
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
    fn given_simple_5x5_grid_messy_corners_count_5() {
        let map = Map::new(vec![
            vec![true, false, true, true, true],
            vec![false, true, true, false, true],
            vec![true, true, false, true, true],
            vec![false, true, false, true, false],
            vec![false, true, true, false, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(5, result);
    }

    #[test]
    fn given_7x7_grid_map_counts_4() {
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
        assert_eq!(4, result);
    }

    #[test]
    fn full_5x5_grid_counts_50() {
        let map = Map::new(vec![
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
            vec![true, true, true, true, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(50, result);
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

    #[test]
    fn map_with_7x7_grid_count_196() {
        let map = Map::new(vec![
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
            vec![true, true, true, true, true, true, true],
        ]);
        let result = count_squares(&map);
        assert_eq!(196, result);
    }

}

