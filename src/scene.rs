//! 3D rendering stuff.

use std::{collections::HashMap, num::NonZero};

use crate::{siteswap::{self, SiteswapItem}, Vec3};

/// Get all unique items of the iterator.
fn unique<T: PartialEq>(iter: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut result = Vec::new();
    for item in iter {
        if !result.contains(&item) {
            result.push(item);
        }
    }
    result
}

/// number of balls to aim for per unit
const BALLS_PER_UNIT: f64 = 4.0 / 300.0;

/// A 3D scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    /// The edges in the scene.
    pub edges: Vec<[Vec3; 2]>,
}

impl Scene {
    /// Render this scene out to siteswap.
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "false positive")]
    pub fn render(&'_ self) -> (siteswap::SiteswapItem<'_>, Vec<Vec3>) {
        let verticies = unique(self.edges.iter().flatten().copied());

        match verticies.len() {
            0..500 => {},
            500..1000 => eprintln!("[WARN] Attempting to render {} verticies; likely will be unstable when loading", verticies.len()),
            1000..2000 => eprintln!("[WARN] Attempting to render {} verticies; will be quite unstable when loading", verticies.len()),
            2000.. => eprintln!("[WARN] Attempting to render {} verticies; will be VERY unstable when loading!", verticies.len()),
        }

        // maps verticies to edges and the number of balls that should on average be going over the edge
        let mut vertex_map = HashMap::<usize, Vec<(usize, f64)>>::new();

        for [v0, v1] in &self.edges {
            let i0 = verticies.iter().position(|v| v == v0).unwrap();
            let i1 = verticies.iter().position(|v| v == v1).unwrap();

            vertex_map
                .entry(i0)
                .and_modify(|e| e.push((i1, v1.dist(*v0) * BALLS_PER_UNIT)))
                .or_insert_with(|| vec![(i1, v1.dist(*v0) * BALLS_PER_UNIT)]);

            vertex_map
                .entry(i1)
                .and_modify(|e| e.push((i0, v0.dist(*v1) * BALLS_PER_UNIT)))
                .or_insert_with(|| vec![(i0, v0.dist(*v1) * BALLS_PER_UNIT)]);
        }

        let mut out = Vec::<SiteswapItem>::new();

        for (i0, _) in verticies.iter().enumerate() {
            let edges = vertex_map.get(&i0).unwrap();

            let mut items = Vec::<SiteswapItem>::new();
            for (i1, balls) in edges {
                eprintln!("[DEBUG] edge {i0}({:?}) to {i1}({:?})", verticies[i0], verticies[*i1]);

                let balls = (balls.floor() as u32).saturating_sub(1).max(1);

                let mut high_dur = 0;

                for i in 0..balls {
                    eprintln!("[DEBUG] ball {i} with duration {}", (i+1)*2);
                    high_dur = i+((i+1)*2);
                    items.push(SiteswapItem::Toss(((i+1)*2) as u8));
                    items.push(SiteswapItem::Pass { to: NonZero::new((i1+1) as u32).unwrap() });
                }

                eprintln!("[DEBUG] will loop in {high_dur} beats");
            }
            out.push(SiteswapItem::Multiplex(items.into()));
        }

        let item = SiteswapItem::Jugglers(out.into());

        let mut average = 0usize;
        let mut num = 0usize;

        item.traverse(&mut |v| if let SiteswapItem::Toss(v) = v {
            average += *v as usize;
            num += 1;
        });

        println!("[DEBUG] average: {}", average as f64 / num as f64);

        (item, verticies)
    }
}