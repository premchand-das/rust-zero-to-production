const MAX_MARKS_PER_SUBJECT: u32 = 100;
const PASS_THRESHOLD: f64 = 40.0;

fn main() {
    let name: &str = "Alex";
    let marks: [u8; 5] = [80, 90, 70, 85, 95];

    // Widen each mark before adding: the total does not fit in u8.
    let total = u32::from(marks[0])
        + u32::from(marks[1])
        + u32::from(marks[2])
        + u32::from(marks[3])
        + u32::from(marks[4]);

    // The array has exactly five elements, so converting its length here is safe.
    let total_possible = MAX_MARKS_PER_SUBJECT * marks.len() as u32;
    let average = f64::from(total) / marks.len() as f64;
    let passed = average >= PASS_THRESHOLD;

    // A preview of conditions (Day 05). The expression evaluates to a char.
    let grade = if average >= 80.0 {
        'A'
    } else if average >= 60.0 {
        'B'
    } else if passed {
        'C'
    } else {
        'F'
    };

    let report: (&str, f64, bool, char) = (name, average, passed, grade);
    let (name, average, passed, grade) = report;

    println!("Student Result");
    println!("Name: {name}");
    println!("Marks: {marks:?}");
    println!("Total: {total}/{total_possible}");
    println!("Average: {average:.1}");
    println!("Passed: {passed}");
    println!("Grade: {grade}");
}
