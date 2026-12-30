wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::log::{self, Level};
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

struct Plugin;

/// One centre hole size of forms A, B and C (DIN 332-1), in mm. The depths of the chamfer (B) and the
/// recess (C) are not listed: they follow from the diameters and the angles.
struct Size {
    /// Pilot diameter.
    d1: f64,
    /// Outer diameter of the 60° cone.
    d2: f64,
    /// Outer diameter of the 120° protective chamfer (form B).
    d3: f64,
    /// Inner and outer diameter of the 60° truncated-cone recess (form C).
    d4: f64,
    d5: f64,
    /// Minimum depth to the tip: from the end face (A) or from the bottom of the recess (C).
    t: f64,
    /// Minimum depth to the tip from the end face, form B.
    t_b: f64,
}

const fn size(d1: f64, d2: f64, d3: f64, d4: f64, d5: f64, t: f64, t_b: f64) -> Size {
    Size { d1, d2, d3, d4, d5, t, t_b }
}

const SIZES: [Size; 11] = [
    size(1.0, 2.12, 3.15, 4.5, 5.0, 1.9, 2.2),
    size(1.25, 2.65, 4.0, 5.3, 6.0, 2.3, 2.7),
    size(1.6, 3.35, 5.0, 6.3, 7.1, 2.9, 3.4),
    size(2.0, 4.25, 6.3, 7.5, 8.5, 3.7, 4.3),
    size(2.5, 5.3, 8.0, 9.0, 10.0, 4.6, 5.4),
    size(3.15, 6.7, 10.0, 11.2, 12.5, 5.9, 6.8),
    size(4.0, 8.5, 12.5, 14.0, 16.0, 7.4, 8.6),
    size(5.0, 10.6, 16.0, 18.0, 20.0, 9.2, 10.8),
    size(6.3, 13.2, 18.0, 22.4, 25.0, 11.5, 12.9),
    size(8.0, 17.0, 22.4, 28.0, 31.5, 14.8, 16.4),
    size(10.0, 21.2, 28.0, 35.5, 40.0, 18.4, 20.4),
];

/// One threaded centre hole of form D (DIN 332-2), in mm. All depths are measured from the end face.
struct Threaded {
    /// Thread diameter d1 and coarse pitch.
    d1: f64,
    pitch: f64,
    /// Tap drill diameter.
    d2: f64,
    /// Diameter of the clearance bore.
    d3: f64,
    /// Outer diameter of the 60° cone.
    d4: f64,
    /// Thread depth.
    t1: f64,
    /// Depth of the tap drill hole, without the tip.
    t2: f64,
    /// Depth of the clearance bore.
    t3: f64,
}

const fn threaded(d1: f64, pitch: f64, d2: f64, d3: f64, d4: f64, t1: f64, t2: f64, t3: f64) -> Threaded {
    Threaded { d1, pitch, d2, d3, d4, t1, t2, t3 }
}

const THREADS: [Threaded; 10] = [
    threaded(3.0, 0.5, 2.5, 3.2, 5.3, 9.0, 12.0, 2.6),
    threaded(4.0, 0.7, 3.3, 4.3, 6.7, 10.0, 14.0, 3.2),
    threaded(5.0, 0.8, 4.2, 5.3, 8.1, 12.5, 17.0, 4.0),
    threaded(6.0, 1.0, 5.0, 6.4, 9.6, 16.0, 21.0, 5.0),
    threaded(8.0, 1.25, 6.8, 8.4, 12.2, 19.0, 25.0, 6.0),
    threaded(10.0, 1.5, 8.5, 10.5, 14.9, 22.0, 30.0, 7.5),
    threaded(12.0, 1.75, 10.2, 13.0, 18.1, 28.0, 37.0, 9.5),
    threaded(16.0, 2.0, 14.0, 17.0, 23.0, 36.0, 45.0, 12.0),
    threaded(20.0, 2.5, 17.5, 21.0, 28.4, 42.0, 53.0, 15.0),
    threaded(24.0, 3.0, 21.0, 25.0, 34.2, 50.0, 63.0, 18.0),
];

/// What to cut, in the axial section: x from the end face into the material, y radial.
struct Shape {
    name: String,
    form: &'static str,
    /// Contour from the mouth to the tip, without the start point on the axis.
    contour: Vec<[f64; 2]>,
    /// Form D: designation, start and end depth of the thread and the radius of its bore.
    thread: Option<(String, f64, f64, f64)>,
}

/// Length of a cone between two diameters with the included angle `angle` in degrees.
fn cone(outer: f64, inner: f64, angle: f64) -> f64 {
    (outer - inner) / 2.0 / (angle / 2.0).to_radians().tan()
}

fn shape(p: &Value) -> Result<Shape, PluginError> {
    let form = match p["form"].as_str().unwrap_or("A") {
        "A" => "A",
        "B" => "B",
        "C" => "C",
        "D" => return threaded_shape(p),
        _ => return Err(invalid("form", "A, B, C or D")),
    };
    let d1: f64 = p["size"].as_str().unwrap_or_default().parse().map_err(|_| invalid("size", "select a size"))?;
    let z = SIZES
        .iter()
        .find(|z| (z.d1 - d1).abs() < 1e-6)
        .ok_or_else(|| invalid("size", format!("no DIN 332 values for d1 = {}", fmt(d1))))?;
    let (mut contour, mouth, t) = match form {
        "A" => (vec![], 0.0, z.t),
        "B" => (vec![[0.0, z.d3 / 2.0]], cone(z.d3, z.d2, 120.0), z.t_b),
        _ => {
            let b = cone(z.d5, z.d4, 60.0);
            (vec![[0.0, z.d5 / 2.0], [b, z.d4 / 2.0]], b, b + z.t)
        }
    };
    contour.extend([
        [mouth, z.d2 / 2.0],
        [mouth + cone(z.d2, z.d1, 60.0), z.d1 / 2.0],
        [t - cone(z.d1, 0.0, 120.0), z.d1 / 2.0],
        [t, 0.0],
    ]);
    let name = format!("Centre hole DIN 332-{form} {}x{}", fmt(z.d1), fmt(z.d2));
    Ok(Shape { name, form, contour, thread: None })
}

fn threaded_shape(p: &Value) -> Result<Shape, PluginError> {
    let text = p["thread"].as_str().unwrap_or_default();
    let z = THREADS
        .iter()
        .find(|z| text == format!("M{}", fmt(z.d1)))
        .ok_or_else(|| invalid("thread", "select a thread from M3 to M24"))?;
    let start = z.t3 + cone(z.d3, z.d2, 90.0);
    let contour = vec![
        [0.0, z.d4 / 2.0],
        [cone(z.d4, z.d3, 60.0), z.d3 / 2.0],
        [z.t3, z.d3 / 2.0],
        [start, z.d2 / 2.0],
        [z.t2, z.d2 / 2.0],
        [z.t2 + cone(z.d2, 0.0, 120.0), 0.0],
    ];
    let designation = format!("M{}x{}", fmt(z.d1), fmt(z.pitch));
    Ok(Shape {
        name: format!("Centre hole DIN 332-D {text}"),
        form: "D",
        contour,
        thread: Some((designation, start, z.t1, z.d2 / 2.0)),
    })
}

/// Material that must remain around and below the centre hole.
const MARGIN: f64 = 0.1;

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 { scale(a, 1.0 / dot(a, a).sqrt()) }

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        std::panic::set_hook(Box::new(|p| log::log(Level::Error, &p.to_string())));
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "centre-hole" => Ok(centre_hole(&params)?.to_string()),
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

fn centre_hole(p: &Value) -> Result<Value, PluginError> {
    let shape = shape(p)?;
    let field = if shape.thread.is_some() { "thread" } else { "size" };
    let outer = 2.0 * shape.contour[0][1];
    let depth = shape.contour[shape.contour.len() - 1][0];

    // End face: a plane whose centre lies on the axis of the shaft or hexagon
    let (body, index) = pick(p, "end_face")?;
    let faces = run("model.faces", json!({ "body": body }))?;
    let list = faces["faces"].as_array().ok_or_else(|| invalid("end_face", "the geometry could not be read"))?;
    let end = list
        .iter()
        .find(|f| f["index"].as_i64() == Some(index))
        .ok_or_else(|| invalid("end_face", format!("face {index} not found")))?;
    if end["surface_type"] != "plane" {
        return Err(invalid("end_face", "the end face must be planar"));
    }
    let u = scale(unit(v3(&end["plane_normal"], "end_face")?), -1.0); // into the material
    let c = v3(&end["centroid"], "end_face")?;
    if !list.iter().any(|f| coaxial(f, c, u)) && !regular(list, c, u) {
        return Err(invalid(
            "end_face",
            "the centre is not clear: select the end face of a shaft or hexagon, centred on its axis",
        ));
    }

    // Check: solid material on the axis, below the tip and around the mouth
    let e = perpendicular(u);
    let g = cross(u, e);
    let at = |x: f64, y: f64, w: f64| add(add(c, scale(u, x)), add(scale(e, y), scale(g, w)));
    let ring = outer / 2.0 + MARGIN;
    let k = ring * std::f64::consts::FRAC_1_SQRT_2;
    let probes = [
        at(0.05, 0.0, 0.0),
        at(depth + MARGIN, 0.0, 0.0),
        at(0.05, ring, 0.0),
        at(0.05, -ring, 0.0),
        at(0.05, 0.0, ring),
        at(0.05, 0.0, -ring),
        at(0.05, k, k),
        at(0.05, k, -k),
        at(0.05, -k, k),
        at(0.05, -k, -k),
    ];
    let probe = run("inspect.classify_points", json!({ "body": body, "points": probes }))?;
    let inside = |i: usize| probe["results"][i]["class"] == "inside";
    if !inside(0) {
        return Err(invalid("end_face", "there is already a hole in the centre of the end face"));
    }
    if !inside(1) {
        return Err(invalid(field, format!("the part is too short: the centre hole is {} mm deep", fmt(depth))));
    }
    if !(2..probes.len()).all(inside) {
        return Err(invalid(
            field,
            format!("the end face is too small: the centre hole has Ø {} at the mouth", fmt(outer)),
        ));
    }

    let mut profile = vec![[0.0, 0.0]];
    profile.extend(&shape.contour);
    let name = &free_name(&shape.name, &["", " Sketch", " Thread"])?;
    let sketch = run(
        "sketch.create",
        json!({ "plane": { "origin": c, "x_dir": u, "y_dir": e }, "name": format!("{name} Sketch") }),
    )?;
    run("sketch.line", json!({ "points": profile, "closed": true }))?;
    run("sketch.finish", json!({}))?;
    let feature = run(
        "solid.revolve",
        json!({ "sketch": sketch["sketch"], "axis": { "type": "sketch_axis", "axis": "x" },
            "operation": "cut", "targets": [body], "name": name }),
    )?;
    let mut features = vec![feature["feature"].clone()];
    let mut thread = Value::Null;
    if let Some((designation, start, end, r)) = &shape.thread {
        // Cosmetic thread on the wall of the tap drill hole, down to the thread depth
        let made = run(
            "solid.thread",
            json!({ "faces": [{ "body": body, "point": at((start + end) / 2.0, *r, 0.0) }],
                "designation": designation, "modeled": false, "extent": "length",
                "from": at(*start, *r, 0.0), "length": end - start, "name": format!("{name} Thread") }),
        )?;
        features.push(made["feature"].clone());
        thread = json!({ "designation": designation, "start": start, "end": end });
    }
    Ok(json!({
        "features": features, "name": name, "form": shape.form,
        "outer_diameter": outer, "depth": depth, "thread": thread
    }))
}

/// Whether `f` is a cylinder or cone (a chamfer) whose axis runs through `c` in the direction `u`.
fn coaxial(f: &Value, c: V3, u: V3) -> bool {
    let (origin, axis) = match f["surface_type"].as_str() {
        Some("cylinder") => (&f["cylinder"]["origin"], &f["cylinder"]["axis"]),
        Some("cone") => (&f["cone"]["apex"], &f["cone"]["axis"]),
        _ => return false,
    };
    let (Ok(o), Ok(a)) = (v3(origin, ""), v3(axis, "")) else {
        return false;
    };
    let a = unit(a);
    let rel = sub(c, o);
    let off = sub(rel, scale(a, dot(rel, a)));
    dot(a, u).abs() > 0.999_999 && dot(off, off).sqrt() < 0.01
}

/// Whether flats parallel to `u` surround `c` evenly, as on a hexagon or square without a chamfer:
/// at least three at the same distance, at equal angles.
fn regular(faces: &[Value], c: V3, u: V3) -> bool {
    let mut flats: Vec<(V3, f64)> = vec![];
    for f in faces.iter().filter(|f| f["surface_type"] == "plane") {
        let (Ok(n), Ok(q)) = (v3(&f["plane_normal"], ""), v3(&f["point"], "")) else {
            continue;
        };
        let n = unit(n);
        let d = dot(sub(q, c), n);
        let known = flats.iter().any(|(m, e)| dot(*m, n) > 0.999_999 && (e - d).abs() < 0.01);
        if dot(n, u).abs() < 1e-3 && d > 0.01 && !known {
            flats.push((n, d));
        }
    }
    flats.iter().any(|(first, d)| {
        let ring: Vec<V3> = flats.iter().filter(|(_, e)| (e - d).abs() < 0.01).map(|(n, _)| *n).collect();
        let side = cross(u, *first);
        ring.len() >= 3
            && (0..ring.len()).all(|i| {
                let (s, k) = (std::f64::consts::TAU * i as f64 / ring.len() as f64).sin_cos();
                let wanted = add(scale(*first, k), scale(side, s));
                ring.iter().any(|n| dot(*n, wanted) > 0.999_99)
            })
    })
}

fn perpendicular(a: V3) -> V3 {
    let w = if a[0].abs() <= a[1].abs() && a[0].abs() <= a[2].abs() {
        [1.0, 0.0, 0.0]
    } else if a[1].abs() <= a[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    unit(cross(a, w))
}

fn pick(p: &Value, key: &str) -> Result<(String, i64), PluginError> {
    let item = &p[key][0];
    match (item["body"].as_str(), item["index"].as_i64()) {
        (Some(body), Some(index)) => Ok((body.to_string(), index)),
        _ => Err(invalid(key, "select a face")),
    }
}

fn v3(v: &Value, key: &str) -> Result<V3, PluginError> {
    let n = |i: usize| v[i].as_f64().ok_or_else(|| invalid(key, "the geometry could not be read"));
    Ok([n(0)?, n(1)?, n(2)?])
}

fn fmt(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// `base`, or `base (2)`, `base (3)`...: SolidCraft refuses two features of the same name (upper and
/// lower case count as the same), so the name must be free with each of the endings `ends`.
fn free_name(base: &str, ends: &[&str]) -> Result<String, PluginError> {
    let design = run("document.inspect", json!({ "timeline": "summary", "bodies": false }))?;
    let taken: Vec<String> = design["timeline"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f["name"].as_str().map(str::to_lowercase))
        .collect();
    let mut name = base.to_string();
    let mut i = 2;
    while ends.iter().any(|end| taken.contains(&format!("{name}{end}").to_lowercase())) {
        name = format!("{base} ({i})");
        i += 1;
    }
    Ok(name)
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(command, e))
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);
