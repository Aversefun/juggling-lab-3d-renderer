//! 3D scene to juggling lab siteswap notation
#![warn(
    missing_docs,
    clippy::missing_docs_in_private_items,
    clippy::pedantic,
    clippy::all,
    clippy::ignore_without_reason
)]

use anyhow::bail;
use juggling_lab_3d_renderer::{Serialize, obj::parse_obj_edge, scene::Scene};

fn main() -> anyhow::Result<()> {
    let args = std::env::args().collect::<Vec<_>>();

    if args.len() < 2 {
        bail!("Please provide the input OBJ.");
    }

    let output_file = args.get(2).unwrap_or(&args[1]);

    let scene = Scene {
        edges: parse_obj_edge(
            std::fs::read_to_string(&args[1])?
                .lines()
                .collect::<Vec<_>>(),
        ),
    };
    let render = scene.render();

    std::fs::write(output_file.to_owned() + ".ss", render.0.serialize()?)?;
    std::fs::write(output_file.to_owned() + ".bp", render.1.serialize()?)?;

    Ok(())
}
