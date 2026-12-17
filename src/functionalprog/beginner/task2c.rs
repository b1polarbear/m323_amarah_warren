// Competence 2C-Beginner
// Task: Higher-order functions, with an example:
// map / filter / fold from the iterator API.

const MIN_SCORE: i32 = 100;
const BONUS: i32 = 50;

// FILTER: keep only the scores that qualify for a bonus.
pub fn qualifying_scores(scores: &[i32]) -> Vec<i32> {
    scores
        .iter()
        .copied()
        .filter(|&score| score >= MIN_SCORE)
        .collect()
}

// MAP: add the bonus to each qualifying score.
pub fn add_bonuses(scores: &[i32]) -> Vec<i32> {
    scores.iter().map(|&score| score + BONUS).collect()
}

// FOLD: start at zero and add each score to the running total.
pub fn total_score(scores: &[i32]) -> i32 {
    scores.iter().fold(0, |total, &score| total + score)
}

pub fn run() {
    println!("-----------------------");
    println!("Competence 2C-Beginner");
    println!("-----------------------");

    let scores = [80, 100, 120];
    println!("\nRound scores: {scores:?}");

    let qualifying = qualifying_scores(&scores);
    println!("After filter: {qualifying:?}");

    let rewarded = add_bonuses(&qualifying);
    println!("After map: {rewarded:?}");

    let total = total_score(&rewarded);
    println!("After fold: {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reward_includes_the_minimum_score() {
        let qualifying = qualifying_scores(&[80, 100, 120]);
        assert_eq!(qualifying, vec![100, 120]);

        let rewarded = add_bonuses(&qualifying);
        assert_eq!(rewarded, vec![150, 170]);
        assert_eq!(total_score(&rewarded), 320);
    }
}