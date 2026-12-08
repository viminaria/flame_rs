use clap::{arg, command, value_parser, Arg, ArgAction};
use config::{Config, File, FileFormat};

use rand::seq::SliceRandom;
use random_choice::random_choice;
use rayon::prelude::*;
use std::{cmp::Ordering, env, io, path::PathBuf, time::Instant};

#[derive(Clone)]
pub(crate) struct Item<T> {
    pub(crate) n: &'static str,
    pub(crate) v: Vec<T>,
}

fn comma(n: u64) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let mut out = String::with_capacity(len + len / 3);
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.chars().rev().collect()
}

fn comma_f(n: f32, decimals: usize) -> String {
    let s = format!("{:.decimals$}", n);
    if let Some(dot) = s.find('.') {
        let int_part = &s[..dot];
        let dec_part = &s[dot..];
        format!(
            "{}{}",
            comma(int_part.parse::<u64>().unwrap_or(0)),
            dec_part
        )
    } else {
        comma(s.parse().unwrap_or(0))
    }
}
fn build_flame(
    stat: &str,
    option_table: Vec<Item<Item<u16>>>,
    flamestat: &str,
    noboss: bool,
    allstat: f32,
    substat: f32,
    att: f32,
    hpmp: f32,
) -> (Vec<(&'static str, u16)>, f32) {
    let tier_weights: Vec<Item<f32>> = vec![
        Item {
            n: "totem",
            v: vec![0.0, 0.0, 0.558, 0.325, 0.065, 0.032, 0.02, 0.0, 0.0],
        },
        Item {
            n: "drop",
            v: vec![0.0, 0.0, 0.25, 0.3, 0.3, 0.14, 0.01, 0.0, 0.0],
        },
        Item {
            n: "pflame",
            v: vec![0.0, 0.0, 0.2, 0.3, 0.36, 0.14, 0.0, 0.0, 0.0],
        },
        Item {
            n: "eflame",
            v: vec![0.0, 0.0, 0.0, 0.29, 0.45, 0.25, 0.01, 0.0, 0.0],
        },
        Item {
            n: "bflame",
            v: vec![0.0, 0.0, 0.0, 0.29, 0.45, 0.25, 0.01, 0.0, 0.0],
        },
        Item {
            n: "abyss",
            v: vec![0.0, 0.0, 0.0, 0.0, 0.63, 0.34, 0.03, 0.0, 0.0],
        },
    ]
    .into_iter()
    .filter(|a| a.n == flamestat)
    .collect();

    // return values
    let mut score = 0.0;
    let mut flame = vec![
        ("str", 0),
        ("dex", 0),
        ("int", 0),
        ("luk", 0),
        ("att", 0),
        ("matt", 0),
        ("hp", 0),
        ("mp", 0),
        ("jmp", 0),
        ("speed", 0),
        ("as", 0),
    ];

    // line weight values
    let mut weights = &tier_weights[0].v[..7];
    let mut lines = 4;

    // set noboss line weight values
    if noboss {
        weights = &tier_weights[0].v[2..];
        let a = [1, 2, 3, 4];
        let lineweights = [0.39, 0.39, 0.18, 0.04];
        let choice = random_choice().random_choice_f32(&a, &lineweights, 1);
        lines = *choice[0];
    }

    // build flame
    for option in option_table
        .choose_multiple(&mut rand::thread_rng(), lines)
        .into_iter()
    {
        // chooses 4 random flame_template from option table
        for choice in random_choice().random_choice_f32(&option.v[0].v, weights, 1) {
            // chooses tier by weight
            // add chosen line to flame
            if option.n == "str" {
                flame[0].1 += *choice;
            } else if option.n == "strdex" {
                flame[0].1 += *choice;
                flame[1].1 += *choice;
            } else if option.n == "strint" {
                flame[0].1 += *choice;
                flame[2].1 += *choice;
            } else if option.n == "strluk" {
                flame[0].1 += *choice;
                flame[3].1 += *choice;
            } else if option.n == "dex" {
                flame[1].1 += *choice;
            } else if option.n == "dexint" {
                flame[1].1 += *choice;
                flame[2].1 += *choice;
            } else if option.n == "dexluk" {
                flame[1].1 += *choice;
                flame[3].1 += *choice;
            } else if option.n == "int" {
                flame[2].1 += *choice;
            } else if option.n == "lukint" {
                flame[2].1 += *choice;
                flame[3].1 += *choice;
            } else if option.n == "luk" {
                flame[3].1 += *choice;
            } else if option.n == "att" {
                flame[4].1 += *choice;
            } else if option.n == "matt" {
                flame[5].1 += *choice;
            } else if option.n == "hp" {
                flame[6].1 += *choice;
            } else if option.n == "mp" {
                flame[7].1 += *choice;
            } else if option.n == "jmp" {
                flame[8].1 += *choice;
            } else if option.n == "speed" {
                flame[9].1 += *choice;
            } else if option.n == "as" {
                flame[10].1 += *choice;
            }
            // score flame
            if stat == "str" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[0].1 as f32
                    + flame[1].1 as f32 * substat;
            } else if stat == "luk" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[3].1 as f32
                    + flame[1].1 as f32 * substat;
            } else if stat == "dex" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[1].1 as f32
                    + flame[0].1 as f32 * substat;
            } else if stat == "int" {
                score = flame[10].1 as f32 * allstat
                    + flame[5].1 as f32 * att
                    + flame[2].1 as f32
                    + flame[3].1 as f32 * substat;
            } else if stat == "kanna" {
                score = flame[10].1 as f32 * allstat
                    + flame[5].1 as f32 * att
                    + flame[2].1 as f32
                    + flame[3].1 as f32 * substat
                    + flame[6].1 as f32 / hpmp
                    + flame[7].1 as f32 / hpmp
            } else if stat == "da" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[6].1 as f32
                    + flame[0].1 as f32 * substat
            } else if stat == "alt_thief" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[3].1 as f32
                    + flame[0].1 as f32 * substat
                    + flame[1].1 as f32 * substat
            } else if stat == "xenon" {
                score = flame[10].1 as f32 * allstat
                    + flame[4].1 as f32 * att
                    + flame[0].1 as f32
                    + flame[1].1 as f32
                    + flame[3].1 as f32
            }
        }
    }
    (flame, score) // add score return value
}

fn inner_main() -> io::Result<PathBuf> {
    let mut exe = env::current_exe()?;
    exe.set_file_name("flame_values.json");
    Ok(exe)
}

fn main() {
    let mut dir = String::new();

    match inner_main() {
        Ok(path) => dir = path.as_path().display().to_string(),
        Err(e) => {
            eprintln!("Error determining executable path: {}", e);
        }
    }

    let builder = Config::builder().add_source(File::new(&dir, FileFormat::Json));

    let mut allstat = 8.0;
    let mut allstat_x = 20.0; // xenon
    let mut substat = 0.10;
    let mut att = 3.0;
    let mut att_d = 20.0; // da
    let mut att_x = 6.0; // xenon
    let mut hpmp = 120.0; // kanna

    match builder.build() {
        Ok(config) => {
            allstat = config.get_float("allstat").unwrap() as f32;
            allstat_x = config.get_float("allstat_x").unwrap() as f32;
            substat = config.get_float("substat").unwrap() as f32;
            att = config.get_float("att").unwrap() as f32;
            att_d = config.get_float("att_d").unwrap() as f32;
            att_x = config.get_float("att_x").unwrap() as f32;
            hpmp = config.get_float("hpmp").unwrap() as f32;
        }
        Err(e) => {
            println!("error parsing: {:?}", e);
        }
    }

    let matches = command!()
    .arg(
        arg!(
            -t --trials <TRIALS> "Amount of times to run the simulator"
        )
        .value_parser(value_parser!(u64))
        .default_value("100000"),
    )
    .arg(
        arg!(
            -s --stat <STAT> "Stat to roll for [options: str, dex, int, luk, kanna, da, xenon, alt_thief]"
        )
        .value_parser(value_parser!(String))
        .default_value("str"),
    )
    .arg(
        arg!(
            -l --level <LEVEL> "Equip level [options: 100-109, 110-119, 120-129, 130-139, 140-149, 150-159, 160-169, 170-179, 180-189, 190-199, 200-249, 250+]"
        )
        .value_parser(value_parser!(String))
        .default_value("250+"),
    )
    .arg(
        arg!(
            -k --keep <THRESHOLD> "Minimum flamescore target"
        )
        .value_parser(value_parser!(f32))
        .default_value("170"),
    )
    .arg(
        arg!(
            -f --flametype <FLAMETYPE> "Type of flame used [options: abyss, totem, drop, pflame, eflame, regcraft, mastercraft, meistercraft, masterfuse, meisterfuse]"
        )
        .value_parser(value_parser!(String))
        .default_value("bflame"),
    )
    .arg(
        arg!(
            --top <NUMBER> "Displays the top scoring flames (max 1000)"
        )
        .value_parser(value_parser!(usize))
        .required(false)
    )
    .arg(
        arg!(
            -c --chance <NUMBER> "Calculates the odds of getting target flame within the specified amount of flames"
        )
        .value_parser(value_parser!(u64))
        .required(false)
    )
    .arg(
        Arg::new("noboss")
            .short('n')
            .long("noboss")
            .help("Simulate non-boss flames")
            .action(ArgAction::SetTrue),
    )
    .get_matches();

    let trials = matches.get_one::<u64>("trials").unwrap();
    let stat = matches.get_one::<String>("stat").unwrap().to_owned();
    let keep = matches.get_one::<f32>("keep").unwrap();
    let level = matches.get_one::<String>("level").unwrap();
    let flametype = matches.get_one::<String>("flametype").unwrap();

    if stat == "da" {
        att = att_d;
    } else if stat == "xenon" {
        att = att_x;
        allstat = allstat_x;
    }

    let mut top: usize = 1;
    if let Some(tops) = matches.get_one::<usize>("top") {
        if *tops > 1000 {
            top = 1000;
        } else if *tops > *trials as usize {
            top = *trials as usize;
        } else {
            top = *tops;
        }
    }

    let mut chance: u64 = 0;
    if let Some(budget) = matches.get_one::<u64>("chance") {
        chance = *budget;
    }

    let mut noboss = false;
    if matches.get_flag("noboss") {
        noboss = matches.get_flag("noboss");
    }

    let now = Instant::now();

    let flat_options: Vec<Item<u16>> = vec![
        Item {
            n: "100-109",
            v: vec![6, 12, 18, 24, 30, 36, 42],
        },
        Item {
            n: "110-119",
            v: vec![6, 12, 18, 24, 30, 36, 42],
        },
        Item {
            n: "120-129",
            v: vec![7, 14, 21, 28, 35, 42, 49],
        },
        Item {
            n: "130-139",
            v: vec![7, 14, 21, 28, 35, 42, 49],
        },
        Item {
            n: "140-149",
            v: vec![8, 16, 24, 32, 40, 48, 56],
        },
        Item {
            n: "150-159",
            v: vec![8, 16, 24, 32, 40, 48, 56],
        },
        Item {
            n: "160-169",
            v: vec![9, 18, 27, 36, 45, 54, 63],
        },
        Item {
            n: "170-179",
            v: vec![9, 18, 27, 36, 45, 54, 63],
        },
        Item {
            n: "180-189",
            v: vec![10, 20, 30, 40, 50, 60, 70],
        },
        Item {
            n: "190-199",
            v: vec![10, 20, 30, 40, 50, 60, 70],
        },
        Item {
            n: "200-249",
            v: vec![11, 22, 33, 44, 55, 66, 77],
        },
        Item {
            n: "250+",
            v: vec![12, 24, 36, 48, 60, 72, 84],
        },
    ]
    .into_par_iter()
    .filter(|a| a.n == level)
    .collect();
    let combo_options: Vec<Item<u16>> = vec![
        Item {
            n: "100-109",
            v: vec![3, 6, 9, 12, 15, 18, 21],
        },
        Item {
            n: "110-119",
            v: vec![3, 6, 9, 12, 15, 18, 21],
        },
        Item {
            n: "120-129",
            v: vec![4, 8, 12, 16, 20, 24, 28],
        },
        Item {
            n: "130-139",
            v: vec![4, 8, 12, 16, 20, 24, 28],
        },
        Item {
            n: "140-149",
            v: vec![4, 8, 12, 16, 20, 24, 28],
        },
        Item {
            n: "150-159",
            v: vec![4, 8, 12, 16, 20, 24, 28],
        },
        Item {
            n: "160-169",
            v: vec![5, 10, 15, 20, 25, 30, 35],
        },
        Item {
            n: "170-179",
            v: vec![5, 10, 15, 20, 25, 30, 35],
        },
        Item {
            n: "180-189",
            v: vec![5, 10, 15, 20, 25, 30, 35],
        },
        Item {
            n: "190-199",
            v: vec![5, 10, 15, 20, 25, 30, 35],
        },
        Item {
            n: "200-249",
            v: vec![6, 12, 18, 24, 30, 36, 42],
        },
        Item {
            n: "250+",
            v: vec![7, 14, 21, 28, 35, 42, 49],
        },
    ]
    .into_par_iter()
    .filter(|a| a.n == level)
    .collect();
    let hpmp_options: Vec<Item<u16>> = vec![
        Item {
            n: "100-109",
            v: vec![300, 600, 900, 1200, 1500, 1800, 2100],
        },
        Item {
            n: "110-119",
            v: vec![330, 660, 990, 1320, 1650, 1980, 2310],
        },
        Item {
            n: "120-129",
            v: vec![360, 720, 1080, 1440, 1800, 2160, 2520],
        },
        Item {
            n: "130-139",
            v: vec![390, 780, 1170, 1560, 1950, 2340, 2730],
        },
        Item {
            n: "140-149",
            v: vec![420, 840, 1260, 1680, 2100, 2520, 2940],
        },
        Item {
            n: "150-159",
            v: vec![450, 900, 1350, 1800, 2250, 2700, 3150],
        },
        Item {
            n: "160-169",
            v: vec![480, 960, 1440, 1920, 2400, 2880, 3360],
        },
        Item {
            n: "170-179",
            v: vec![510, 1020, 1530, 2040, 2550, 3060, 3570],
        },
        Item {
            n: "180-189",
            v: vec![540, 1080, 1620, 2160, 2700, 3240, 3780],
        },
        Item {
            n: "190-199",
            v: vec![570, 1140, 1710, 2280, 2850, 3420, 3990],
        },
        Item {
            n: "200-249",
            v: vec![600, 1200, 1800, 2400, 3000, 3600, 4200],
        },
        Item {
            n: "250+",
            v: vec![700, 1400, 2100, 2800, 3500, 4200, 4900],
        },
    ]
    .into_par_iter()
    .filter(|a| a.n == level)
    .collect();
    let basic_options: Vec<Item<u16>> = vec![
        Item {
            n: "100-109",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "110-119",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "120-129",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "130-139",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "140-149",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "150-159",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "160-169",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "170-179",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "180-189",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "190-199",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "200-249",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
        Item {
            n: "250+",
            v: vec![1, 2, 3, 4, 5, 6, 7],
        },
    ]
    .into_par_iter()
    .filter(|a| a.n == level)
    .collect();
    let option_table: Vec<Item<Item<u16>>> = vec![
        Item {
            n: "str",
            v: flat_options.to_vec(),
        },
        Item {
            n: "dex",
            v: flat_options.to_vec(),
        },
        Item {
            n: "int",
            v: flat_options.to_vec(),
        },
        Item {
            n: "luk",
            v: flat_options.to_vec(),
        },
        Item {
            n: "strdex",
            v: combo_options.to_vec(),
        },
        Item {
            n: "strint",
            v: combo_options.to_vec(),
        },
        Item {
            n: "strluk",
            v: combo_options.to_vec(),
        },
        Item {
            n: "dexint",
            v: combo_options.to_vec(),
        },
        Item {
            n: "dexluk",
            v: combo_options.to_vec(),
        },
        Item {
            n: "lukint",
            v: combo_options.to_vec(),
        },
        Item {
            n: "hp",
            v: hpmp_options.to_vec(),
        },
        Item {
            n: "mp",
            v: hpmp_options.to_vec(),
        },
        Item {
            n: "def",
            v: basic_options.to_vec(),
        },
        Item {
            n: "lvlred",
            v: basic_options.to_vec(),
        },
        Item {
            n: "att",
            v: basic_options.to_vec(),
        },
        Item {
            n: "matt",
            v: basic_options.to_vec(),
        },
        Item {
            n: "spd",
            v: basic_options.to_vec(),
        },
        Item {
            n: "jmp",
            v: basic_options.to_vec(),
        },
        Item {
            n: "as",
            v: basic_options.to_vec(),
        },
    ];

    let batch_size = 50_000usize;
    let mut qual_count: u64 = 0;
    let mut flame_collection: Vec<(Vec<(&'static str, u16)>, f32)> = Vec::new();
    let mut last_pct: u8 = 0;

    for chunk_start in (0..*trials as usize).step_by(batch_size) {
        let end = (chunk_start + batch_size).min(*trials as usize);
        let batch_results: Vec<_> = (chunk_start..end)
            .into_par_iter()
            .map(|_| {
                build_flame(
                    &stat,
                    option_table.clone(),
                    flametype,
                    noboss,
                    allstat,
                    substat,
                    att,
                    hpmp,
                )
            })
            .filter(|f| f.1 >= *keep)
            .collect();

        qual_count += batch_results.len() as u64;
        flame_collection.extend(batch_results);

        let pct = (end as f64 / *trials as f64 * 100.0).round() as u8;
        if pct != last_pct {
            eprint!("\rProgress: {}%", pct);
            last_pct = pct;
        }

        if flame_collection.len() > top {
            flame_collection.sort_by(
                |a: &(Vec<(&'static str, u16)>, f32), b: &(Vec<(&'static str, u16)>, f32)| {
                    if a.1 < b.1 {
                        Ordering::Greater
                    } else if a.1 == b.1 {
                        Ordering::Equal
                    } else {
                        Ordering::Less
                    }
                },
            );
            flame_collection.truncate(top);
        }
    }
    eprintln!("\rProgress: 100%\r\x1b[K");
    flame_collection.truncate(top);

    let average_flames = if qual_count > 0 {
        *trials as f32 / qual_count as f32
    } else {
        0.0
    };

    println!(
        "Settings - Trials: {}, Flametype: {}, Stat: {}, Level: {} \n",
        comma(*trials),
        flametype,
        stat,
        level
    );
    if noboss {
        println!("Noboss: {}", noboss)
    }
    println!("Results:");
    println!(
        "Flames over {} flamescore: {}/{} \n",
        *keep,
        comma(qual_count),
        comma(*trials)
    );
    println!("Average flames: {}", comma(average_flames.ceil() as u64));
    if flametype == "bflame" {
        if average_flames.ceil() * 0.003 >= 1000.0 {
            println!(
                "Average cost: {:.5}T",
                comma_f(average_flames.ceil() * 0.000003, 5)
            );
        } else {
            println!(
                "Average cost: {:.5}b",
                comma_f(average_flames.ceil() * 0.003, 5)
            );
        }
    }
    println!("\n");
    if chance > 0 {
        let odds: f32 = 1.0 - ((1.0 - qual_count as f32 / *trials as f32).powi(chance as i32));
        println!(
            "Chance of getting within {} flames: {:.3}% \n",
            &chance,
            odds * 100.0
        );
    }
    if top > 1 {
        println!("\nTop {} flames:", top);
        for (i, flame) in flame_collection.iter().enumerate().take(top) {
            let bonuses: Vec<String> = flame
                .0
                .iter()
                .filter(|e| e.1 > 0)
                .map(|n| format!("{}={}", n.0.to_uppercase(), n.1))
                .collect();

            println!(
                "  {}. {} (score: {:.2})",
                i + 1,
                bonuses.join(", "),
                flame.1
            );
        }
    } else {
        for flame in flame_collection.iter() {
            let bonuses: Vec<(String, u16)> = flame
                .0
                .iter()
                .filter(|e| e.1 > 0)
                .map(|n| (n.0.to_uppercase(), n.1))
                .collect();

            println!(
                "\nFlame: {}",
                bonuses
                    .iter()
                    .map(|(s, v)| format!("{}={}", s, v))
                    .collect::<Vec<_>>()
                    .join(", ")
            );

            println!("Score: {:.2}\n", flame.1);
        }
    }
    let elapsed = now.elapsed();
    println!("time: {:.3?}", elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── comma ──────────────────────────────────────────────────────

    #[test]
    fn comma_zero() {
        assert_eq!(comma(0), "0");
    }

    #[test]
    fn comma_small() {
        assert_eq!(comma(123), "123");
    }

    #[test]
    fn comma_thousands() {
        assert_eq!(comma(1234), "1,234");
    }

    #[test]
    fn comma_millions() {
        assert_eq!(comma(1_234_567), "1,234,567");
    }

    #[test]
    fn comma_billions() {
        assert_eq!(comma(12_345_678_901), "12,345,678,901");
    }

    #[test]
    fn comma_max_u64() {
        assert_eq!(comma(u64::MAX), "18,446,744,073,709,551,615");
    }

    // ── comma_f ────────────────────────────────────────────────────

    #[test]
    fn comma_f_basic() {
        assert_eq!(comma_f(123.456, 1), "123.5");
    }

    #[test]
    fn comma_f_thousands() {
        assert_eq!(comma_f(1234.5, 2), "1,234.50");
    }

    #[test]
    fn comma_f_millions() {
        assert_eq!(comma_f(1_234_567.89, 3), "1,234,567.875");
    }

    #[test]
    fn comma_f_zero_decimals() {
        assert_eq!(comma_f(1234.0, 0), "1,234");
    }

    // ── build_flame core invariants ────────────────────────────────

    fn inner(uv: Vec<u16>) -> Item<u16> {
        Item { n: "", v: uv }
    }

    fn sample_option_table() -> Vec<Item<Item<u16>>> {
        vec![
            Item {
                n: "str",
                v: vec![inner(vec![10, 20, 30, 40, 50, 60, 70])],
            },
            Item {
                n: "dex",
                v: vec![inner(vec![5, 10, 15, 20, 25, 30, 35])],
            },
            Item {
                n: "int",
                v: vec![inner(vec![8, 16, 24, 32, 40, 48, 56])],
            },
            Item {
                n: "luk",
                v: vec![inner(vec![7, 14, 21, 28, 35, 42, 49])],
            },
            Item {
                n: "att",
                v: vec![inner(vec![1, 2, 3, 4, 5, 6, 7])],
            },
            Item {
                n: "matt",
                v: vec![inner(vec![2, 4, 6, 8, 10, 12, 14])],
            },
            Item {
                n: "hp",
                v: vec![inner(vec![100, 200, 300, 400, 500, 600, 700])],
            },
            Item {
                n: "mp",
                v: vec![inner(vec![50, 100, 150, 200, 250, 300, 350])],
            },
            Item {
                n: "jmp",
                v: vec![inner(vec![1, 2, 3, 4, 5, 6, 7])],
            },
            Item {
                n: "speed",
                v: vec![inner(vec![1, 2, 3, 4, 5, 6, 7])],
            },
            Item {
                n: "as",
                v: vec![inner(vec![1, 2, 3, 4, 5, 6, 7])],
            },
        ]
    }

    fn build_all_stats() -> Vec<Item<Item<u16>>> {
        vec![
            Item {
                n: "str",
                v: vec![inner(vec![10, 20, 30, 40, 50, 60, 70])],
            },
            Item {
                n: "dex",
                v: vec![inner(vec![5, 10, 15, 20, 25, 30, 35])],
            },
            Item {
                n: "int",
                v: vec![inner(vec![8, 16, 24, 32, 40, 48, 56])],
            },
            Item {
                n: "luk",
                v: vec![inner(vec![7, 14, 21, 28, 35, 42, 49])],
            },
            Item {
                n: "strdex",
                v: vec![inner(vec![5, 10, 15, 20, 25, 30, 35])],
            },
            Item {
                n: "strint",
                v: vec![inner(vec![5, 10, 15, 20, 25, 30, 35])],
            },
            Item {
                n: "as",
                v: vec![inner(vec![1, 2, 3, 4, 5, 6, 7])],
            },
        ]
    }

    #[test]
    fn build_flame_returns_11_entries() {
        let (flame, _score) = build_flame(
            "str",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert_eq!(flame.len(), 11);
    }

    #[test]
    fn build_flame_all_values_non_negative() {
        let (flame, _score) = build_flame(
            "str",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        // u16 can never be negative by type system; verify array is populated.
        assert!(!flame.is_empty());
    }

    #[test]
    fn build_flame_score_is_non_negative() {
        let (_flame, score) = build_flame(
            "str",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert!(score >= 0.0, "Score should be non-negative");
    }

    #[test]
    fn build_flame_all_stat_types_no_crash() {
        let table = sample_option_table();
        let stats = ["str", "dex", "int", "luk"];
        for stat in stats {
            let (flame, score) =
                build_flame(stat, table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);
            assert_eq!(flame.len(), 11);
            assert!(score >= 0.0);
        }
    }

    #[test]
    fn build_flame_kanna_no_crash() {
        let (flame, score) = build_flame(
            "kanna",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert_eq!(flame.len(), 11);
        assert!(score >= 0.0);
    }

    #[test]
    fn build_flame_da_no_crash() {
        let (flame, score) = build_flame(
            "da",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert_eq!(flame.len(), 11);
        assert!(score >= 0.0);
    }

    #[test]
    fn build_flame_xenon_no_crash() {
        let (flame, score) = build_flame(
            "xenon",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert_eq!(flame.len(), 11);
        assert!(score >= 0.0);
    }

    #[test]
    fn build_flame_alt_thief_no_crash() {
        let (flame, score) = build_flame(
            "alt_thief",
            sample_option_table(),
            "bflame",
            false,
            8.0,
            0.1,
            3.0,
            120.0,
        );
        assert_eq!(flame.len(), 11);
        assert!(score >= 0.0);
    }

    #[test]
    fn build_flame_all_flametypes_no_crash() {
        let table = sample_option_table();
        for ft in ["abyss", "totem", "drop", "pflame", "eflame", "bflame"] {
            let (flame, score) = build_flame("str", table.clone(), ft, false, 8.0, 0.1, 3.0, 120.0);
            assert_eq!(flame.len(), 11);
            assert!(score >= 0.0);
        }
    }

    #[test]
    fn build_flame_all_combos_no_crash() {
        let table = build_all_stats();
        for stat in ["str", "luk", "dex", "int"] {
            let (flame, score) =
                build_flame(stat, table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);
            assert_eq!(flame.len(), 11);
            assert!(score >= 0.0);
        }
    }

    #[test]
    fn build_flame_str_stat_includes_str_value() {
        let table = sample_option_table();
        // With non-zero weights there's a chance str > 0; run enough trials
        let mut any_positive = false;
        for _ in 0..100 {
            let (flame, _) =
                build_flame("str", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);
            if flame[0].1 > 0 {
                any_positive = true;
                break;
            }
        }
        assert!(any_positive, "STR should occasionally be positive");
    }

    #[test]
    fn build_flame_higher_allstat_increases_score() {
        let table = sample_option_table();
        let mut scores_low: Vec<f32> = Vec::new();
        let mut scores_high: Vec<f32> = Vec::new();
        for _ in 0..50 {
            let (_, s) = build_flame("str", table.clone(), "bflame", false, 4.0, 0.1, 3.0, 120.0);
            scores_low.push(s);
            let (_, h) = build_flame("str", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);
            scores_high.push(h);
        }
        // Higher allstat multiplier should yield higher average score
        let avg_low = scores_low.iter().sum::<f32>() / scores_low.len() as f32;
        let avg_high = scores_high.iter().sum::<f32>() / scores_high.len() as f32;
        assert!(
            avg_high > avg_low,
            "Higher allstat should increase average score ({} vs {})",
            avg_high,
            avg_low
        );
    }

    // ── filter correctness ─────────────────────────────────────────

    #[test]
    fn level_filter_single_match() {
        let levels: Vec<Item<u16>> = vec![
            Item {
                n: "100-109",
                v: vec![6, 12],
            },
            Item {
                n: "250+",
                v: vec![12, 24],
            },
        ]
        .into_par_iter()
        .filter(|a| a.n == "250+")
        .collect();
        assert_eq!(levels.len(), 1);
        assert_eq!(levels[0].v, vec![12, 24]);
    }

    // ── score formula sanity checks ────────────────────────────────

    #[test]
    fn build_flame_score_ordering() {
        let table = sample_option_table();
        for _ in 0..500 {
            let (flame, score) =
                build_flame("str", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);

            // Verify the reported score matches the formula:
            // allstat * as + att * att_val + str + substat * dex
            let expected = flame[10].1 as f32 * 8.0
                + flame[4].1 as f32 * 3.0
                + flame[0].1 as f32
                + flame[1].1 as f32 * 0.1;

            let diff = (score - expected).abs();
            assert!(
                diff < 0.5,
                "Score {} should be ~{}, flame={:?}",
                score,
                expected,
                flame
            );
        }
    }

    #[test]
    fn build_flame_luk_score_ordering() {
        let table = sample_option_table();
        for _ in 0..500 {
            let (flame, score) =
                build_flame("luk", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);

            // luk formula: allstat * as + att * att_val + luk + substat * dex
            let expected = flame[10].1 as f32 * 8.0
                + flame[4].1 as f32 * 3.0
                + flame[3].1 as f32
                + flame[1].1 as f32 * 0.1;

            let diff = (score - expected).abs();
            assert!(
                diff < 0.5,
                "LUK score {} should be ~{}, flame={:?}",
                score,
                expected,
                flame
            );
        }
    }

    #[test]
    fn build_flame_int_score_ordering() {
        let table = sample_option_table();
        for _ in 0..500 {
            let (flame, score) =
                build_flame("int", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);

            // int formula: allstat * as + att * matt_val + int + substat * luk
            let expected = flame[10].1 as f32 * 8.0
                + flame[5].1 as f32 * 3.0
                + flame[2].1 as f32
                + flame[3].1 as f32 * 0.1;

            let diff = (score - expected).abs();
            assert!(
                diff < 0.5,
                "INT score {} should be ~{}, flame={:?}",
                score,
                expected,
                flame
            );
        }
    }

    #[test]
    fn build_flame_dex_score_ordering() {
        let table = sample_option_table();
        for _ in 0..500 {
            let (flame, score) =
                build_flame("dex", table.clone(), "bflame", false, 8.0, 0.1, 3.0, 120.0);

            // dex formula: allstat * as + att * att_val + dex + substat * str
            let expected = flame[10].1 as f32 * 8.0
                + flame[4].1 as f32 * 3.0
                + flame[1].1 as f32
                + flame[0].1 as f32 * 0.1;

            let diff = (score - expected).abs();
            assert!(
                diff < 0.5,
                "DEX score {} should be ~{}, flame={:?}",
                score,
                expected,
                flame
            );
        }
    }
}
