const LESSON_TARGET: u32 = 10;

fn main() {
    let learner = "  Alex  ";
    let learner = learner.trim();

    let mut completed: u32 = 2;
    completed += 1;
    completed += 1;

    let remaining = LESSON_TARGET - completed;
    let progress = completed * 100 / LESSON_TARGET;

    println!("Study Progress");
    println!("Learner: {learner}");
    println!("Completed: {completed}/{LESSON_TARGET}");
    println!("Remaining: {remaining}");
    println!("Progress: {progress}%");
}
