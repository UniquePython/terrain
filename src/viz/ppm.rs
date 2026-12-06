use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::grid::Grid;

pub(crate) fn write_p3(grid: &Grid<u8>, path: &Path) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    write!(
        writer,
        "P3\n{} {}\n{}\n",
        grid.width(),
        grid.height(),
        u8::MAX
    )?;

    for (idx, &value) in grid.iter() {
        write!(writer, "{value} {value} {value}\t")?;

        if idx.x() == grid.width() - 1 {
            writeln!(writer)?;
        }
    }

    writer.flush()?;
    Ok(())
}
