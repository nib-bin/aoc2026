extern crate helpf;

mod y2026 {
    pub mod day00;
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
}

fn main() {
    y2026::day00::solve();
    y2026::day01::solve();
    y2026::day02::solve();
    // y2026::day03::solve();
    y2026::day04::solve();
    y2026::day05::solve();
    y2026::day06::solve();
}
