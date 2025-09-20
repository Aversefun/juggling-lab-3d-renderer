//! OBJ parser.

use crate::Vec3;

/// Parse an OBJ.
///
/// # Panics
/// Because I'm lazy, it panics when an error is encountered.
#[must_use]
pub fn parse_obj_edge<'a>(lines: impl AsRef<[&'a str]>) -> Vec<[Vec3; 2]> {
    parse_obj_tri(lines)
        .iter()
        .flat_map(|v| [[v[0], v[1]], [v[1], v[2]], [v[2], v[0]]])
        .collect()
}

/// Parse an OBJ.
///
/// # Panics
/// Because I'm lazy, it panics when an error is encountered.
#[must_use]
pub fn parse_obj_tri<'a>(lines: impl AsRef<[&'a str]>) -> Vec<[Vec3; 3]> {
    let lines = lines.as_ref();

    let mut points = Vec::<Vec3>::with_capacity(lines.len() / 2);
    let mut faces = Vec::<[usize; 3]>::with_capacity(lines.len() / 2);

    for line in lines {
        let mut line = line.trim();
        let line_chars = line.chars().collect::<Vec<char>>();
        if line_chars.len() < 2 {
            continue;
        }
        // SAFETY: The line isn't short ^^^
        let first_chars = [unsafe { line_chars.first().unwrap_unchecked() }, unsafe {
            line_chars.get(1).unwrap_unchecked()
        }];
        line = &line[2..];
        match first_chars {
            ['v', ' '] => {
                let coord_strs = line.split_whitespace().collect::<Vec<_>>();
                let coords: [f64; 3] = [
                    coord_strs[0].parse().unwrap(),
                    coord_strs[1].parse().unwrap(),
                    coord_strs[2].parse().unwrap(),
                ];
                points.push(Vec3 {
                    x: coords[0],
                    y: coords[1],
                    z: coords[2],
                });
            }
            ['f', ' '] => {
                let coords: Vec<usize> = line
                    .split_whitespace()
                    .map(|v| v.split('/').next().unwrap())
                    .map(|v| v.parse().unwrap())
                    .collect::<Vec<_>>();
                let mut coords_tri: Vec<[usize; 3]>;
                match coords.len() {
                    3 => {
                        coords_tri = vec![[coords[0], coords[1], coords[2]]];
                    }
                    4 => {
                        coords_tri = vec![[coords[0], coords[1], coords[2]], [coords[0], coords[2], coords[3]]];
                    }
                    _ => panic!("can only handle triangle and rectangles")
                }
                faces.append(&mut coords_tri);
            }
            _ => (),
        }
    }

    faces
        .iter()
        .map(|v| [points[v[0]-1], points[v[1]-1], points[v[2]-1]])
        .collect()
}