// Every mob and every held item in many states (queries, settings and
// variants picked from a seed), each quad's sprite, UV and the rest of it as
// one record. tools/texels.py compares two of these, from before and after a
// change that must not show, by the texels the quads take.
// usage: texels <assets root> <out> <part> <parts> <seeds>
use ans_beyond_engine::assets::{packed, Dir, Source};
use ans_beyond_engine::host::{Host, MobFrame};
use ans_beyond_engine::molang::{Env, Scope, Value};
use std::collections::HashMap;
use std::io::Write;

struct Fuzz {
    seed: u64,
    main: String,
    off: String,
    t: f64,
}

fn hash(seed: u64, s: &str) -> u64 {
    s.bytes().fold(seed ^ 0xCBF2_9CE4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20
}

impl Env for Fuzz {
    fn query(&mut self, _: &mut Scope, name: &str, args: &[Value]) -> Value {
        let slot_off = args.first().and_then(|a| a.as_str()).is_some_and(|a| a.contains("offhand"));
        let item = if slot_off { &self.off } else { &self.main };
        match name {
            "get_equipped_item_name" => return Value::str(item.strip_prefix("minecraft:").unwrap_or(item)),
            "is_item_name_any" => return Value::bool(args.iter().filter_map(|a| a.as_str()).any(|n| n == item)),
            "life_time" | "time_stamp" | "anim_time" => return Value::Num(self.t as f32),
            "model_scale" => return Value::Num(1.0),
            _ => {}
        }
        let h = hash(self.seed, &format!("{name}{args:?}"));
        Value::Num(if name.starts_with("is_") || name.starts_with("has_") || name.contains("any") {
            (h % 3 == 0) as i32 as f32
        } else if name.contains("variant") || name.contains("skin") || name.contains("color") {
            (h % 12) as f32
        } else {
            [0.0, 0.0, 1.0, 0.5, 2.0, 7.0][(h % 6) as usize]
        })
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = a[1].clone();
    let src = Dir(root.clone().into());
    let (part, parts, seeds): (usize, usize, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap());
    let pack = ans_beyond_engine::json::parse(std::str::from_utf8(&packed("assets/ans/attachable/_index.json", |p| std::fs::read(format!("{root}/{p}")).ok()).unwrap()).unwrap()).unwrap();
    let mut items: Vec<String> = pack.get("items").unwrap().entries().iter().map(|(k, _)| k.clone()).collect();
    items.sort();
    let mobs: Vec<String> = std::fs::read_to_string(&a[6]).unwrap().lines().map(str::to_string).collect();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap());
    let mut names: HashMap<String, u32> = HashMap::new();
    let mut list: Vec<String> = Vec::new();
    let mut id = 0u32;
    for seed in 0..seeds {
        let mut host = Host::default();
        host.load_settings(&src);
        if seed > 0 {
            for d in host.settings.defs.iter().map(|d| (d.id.clone(), d.options.clone())).collect::<Vec<_>>() {
                if !d.1.is_empty() && hash(seed, &d.0) % 2 == 0 {
                    host.settings.chosen.insert(d.0.clone(), d.1[(hash(seed + 99, &d.0) % d.1.len() as u64) as usize].clone());
                }
            }
        }
        let cases: Vec<(String, [String; 2], [String; 4], bool)> = mobs
            .iter()
            .flat_map(|m| (0..4).map(|_| (m.clone(), Default::default(), Default::default(), false)).collect::<Vec<_>>())
            .chain(items.iter().map(|i| {
                let main = hash(seed, i) % 3 != 0;
                let held = if main { [i.clone(), String::new()] } else { [String::new(), i.clone()] };
                ("minecraft:player".to_string(), held, Default::default(), hash(seed + 7, i) % 2 == 0)
            }))
            .collect();
        for (k, (kind, held, worn, fp)) in cases.iter().enumerate() {
            id += 1;
            if k % parts != part {
                continue;
            }
            let s = hash(seed.wrapping_mul(7919) + k as u64, kind);
            for i in 0..5 {
                host.begin_frame();
                let mut env = Fuzz { seed: s, main: held[0].clone(), off: held[1].clone(), t: 3.0 + i as f64 * 0.21 };
                let vars = [("is_first_person", *fp as i32 as f32), ("bob_animation", 1.0), ("attack_time", if s % 4 == 0 { i as f32 / 6.0 } else { 0.0 }), ("is_holding_right", !held[0].is_empty() as i32 as f32), ("is_holding_left", !held[1].is_empty() as i32 as f32)];
                let ctx = [("player_arm_height", 1.0), ("player_offhand_arm_height", 1.0)];
                let f = MobFrame { id, kind, age_ticks: 60.0 + i as f64 * 4.2, hurt: s % 5 == 0, on_fire: s % 7 == 0, skin: (kind == "minecraft:player").then_some("entity/player/wide/steve"), vars: &vars, context: &ctx, held: [&held[0], &held[1]], worn: [&worn[0], &worn[1], &worn[2], &worn[3]] };
                host.draw_mob(&src, &f, &mut env);
                if i % 2 == 1 {
                    continue;
                }
                for q in &host.quads {
                    let n = *names.entry(q.sprite.to_string()).or_insert_with(|| {
                        list.push(q.sprite.to_string());
                        list.len() as u32 - 1
                    });
                    let mut rest = q.tint as u64 ^ (q.full_bright as u64) << 40;
                    for c in q.corners.iter().flatten() {
                        rest = (rest.rotate_left(7) ^ c.to_bits() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    }
                    out.write_all(&n.to_le_bytes()).unwrap();
                    for v in q.uv {
                        out.write_all(&v.to_le_bytes()).unwrap();
                    }
                    out.write_all(&((rest >> 32) as u32).to_le_bytes()).unwrap();
                }
            }
        }
    }
    std::fs::write(format!("{}.names", a[2]), list.join("\n")).unwrap();
}
