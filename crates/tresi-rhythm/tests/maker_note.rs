mod damage;
use damage::{DAMAGES, loop_of};
use tresi_rhythm::maker::{SHEETS, grade::{PASS, grade}};

#[test]
fn explore() {
    for sheet in SHEETS {
        let old: &[u32] = if sheet.id == "trap" { &[5, 7, 9] } else { &[1, 3, 4, 5] };
        for &v in old {
            let grades: Vec<_> = (0..150).map(|n| grade(sheet, &loop_of(sheet.id, v, n))).collect();
            let pass = grades.iter().filter(|g| g.total >= PASS).count();
            let mean = grades.iter().map(|g| g.total).sum::<f64>() / 150.0;
            let min = grades.iter().map(|g| g.total).fold(100.0, f64::min);
            println!("== {} {v} : reçues {pass}/150 moyenne {mean:.1} min {min:.1}", sheet.id);
            for i in 0..grades[0].marks.len() {
                let m: f64 = grades.iter().map(|g| g.marks[i].score).sum::<f64>() / 150.0;
                let low = grades.iter().map(|g| &g.marks[i]).min_by(|a, b| a.score.total_cmp(&b.score)).unwrap();
                if m < 99.95 { println!("   {:28} {m:5.1} min {:5.1} {}", low.dimension.label(), low.score, low.why.chars().take(150).collect::<String>()); }
            }
        }
        let v = if sheet.id == "trap" { [7, 9] } else { [3, 5] };
        for v in v { for (name, d, _) in DAMAGES {
            let bad = (0..150).filter(|&n| grade(sheet, &d(&loop_of(sheet.id, v, n), &loop_of(sheet.id, v, n + 1))).total < PASS).count();
            println!("  {} {v} {name} : refusées {bad}/150", sheet.id);
        } }
    }
}
