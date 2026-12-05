use crate::element_category::ElementCategory;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PeriodicCell {
    pub(crate) symbol: String,
    pub(crate) name: String,
    pub(crate) atomic_number: u32,
    pub(crate) category: ElementCategory,
    pub(crate) row: u32,
    pub(crate) column: u32,
    pub(crate) grid_row: u32,
}

impl PeriodicCell {
    const F_BLOCK_FIRST_COLUMN: u32 = 3;
    const LANTHANIDE_ROW: u32 = 8;
    const ACTINIDE_ROW: u32 = 9;

    pub(crate) fn place(elements: &[crate::element_summary::ElementSummary]) -> Vec<Self> {
        let mut ordered: Vec<_> = elements.iter().collect();
        let mut lanthanides = 0;
        let mut actinides = 0;

        ordered.sort_by_key(|element| element.atomic_number);

        ordered
            .into_iter()
            .map(|element| {
                let (row, column, grid_row) = match element.group {
                    Some(group) => (element.period, group, element.period),
                    None => {
                        let (row, placed) = if element.period == 6 {
                            (Self::LANTHANIDE_ROW, &mut lanthanides)
                        } else {
                            (Self::ACTINIDE_ROW, &mut actinides)
                        };
                        let column = Self::F_BLOCK_FIRST_COLUMN + *placed;

                        *placed += 1;

                        (row, column, row + 1)
                    }
                };

                Self {
                    symbol: element.symbol.clone(),
                    name: element.name.clone(),
                    atomic_number: element.atomic_number,
                    category: element.category,
                    row,
                    column,
                    grid_row,
                }
            })
            .collect()
    }

    pub(crate) fn neighbor<'a>(cells: &'a [Self], from: &Self, step: crate::grid_step::GridStep) -> Option<&'a Self> {
        use crate::grid_step::GridStep;

        let in_row = cells.iter().filter(|cell| cell.row == from.row);
        let in_column = cells.iter().filter(|cell| cell.column == from.column);
        let distance = |first: u32, second: u32| first.abs_diff(second);

        match step {
            GridStep::Left => {
                in_row.filter(|cell| cell.column < from.column).min_by_key(|cell| distance(cell.column, from.column))
            }
            GridStep::Right => {
                in_row.filter(|cell| cell.column > from.column).min_by_key(|cell| distance(cell.column, from.column))
            }
            GridStep::Up => {
                in_column.filter(|cell| cell.row < from.row).min_by_key(|cell| distance(cell.row, from.row))
            }
            GridStep::Down => {
                in_column.filter(|cell| cell.row > from.row).min_by_key(|cell| distance(cell.row, from.row))
            }
            GridStep::RowStart => in_row.min_by_key(|cell| cell.column),
            GridStep::RowEnd => in_row.max_by_key(|cell| cell.column),
        }
    }
}
