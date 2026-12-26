//! Prints a table with each column as wide as its widest cell, and the numbers to the right.
// By cfigueiroa.

use std::fmt;

enum Cell {
    Text(String),
    Number(f64),
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let width = f.width().unwrap_or(0);
        match self {
            Cell::Text(text) => write!(f, "{text:<width$}"),
            Cell::Number(number) => write!(f, "{number:>width$.2}"),
        }
    }
}

struct Table {
    rows: Vec<Vec<Cell>>,
}

impl Table {
    fn widths(&self) -> Vec<usize> {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        (0..columns)
            .map(|k| {
                let cells = self.rows.iter().filter_map(|row| row.get(k));
                cells.map(|cell| cell.to_string().chars().count()).max().unwrap_or(0)
            })
            .collect()
    }
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let widths = self.widths();
        for row in &self.rows {
            let cells: Vec<String> = row.iter().zip(&widths).map(|(cell, &width)| format!("{cell:width$}")).collect();
            writeln!(f, "| {} |", cells.join(" | "))?;
        }
        Ok(())
    }
}

fn main() {
    let sold = [("pão de queijo", 4.5, 120), ("café", 6.0, 87), ("suco", 9.25, 31)];
    let mut rows: Vec<Vec<Cell>> = vec![["what", "price", "sold"].map(|it| Cell::Text(it.to_string())).into()];
    for (what, price, count) in sold {
        rows.push(vec![Cell::Text(what.to_string()), Cell::Number(price), Cell::Number(price * f64::from(count))]);
    }
    print!("{}", Table { rows });
}
