//Employees with no meetings scheduled
//Given a list of employees and their scheduled meetings, determine the overlapping time
//Multidimensional Arrays,Nested Loops
use std::cmp;
fn overlapping_meetings(meetings_a: Vec<Vec<i32>>, meetings_b: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut intersections: Vec<Vec<i32>> = Vec::new();
    for i in 0..meetings_a.len() {
        for j in 0..meetings_b.len() {
            let start_a = meetings_a[i][0];
            let end_a = meetings_a[i][1];
            let start_b = meetings_b[j][0];
            let end_b = meetings_b[j][1];

            let overlap_status = overlap(start_a, end_a, start_b, end_b);
            match overlap_status {
                Some(time) => intersections.push(time),
                None => {
                    continue;
                }
            }
        }
    }
    intersections
}

fn overlap(start_a: i32, end_a: i32, start_b: i32, end_b: i32) -> Option<Vec<i32>> {
    let mut intersection_time: Vec<i32> = Vec::new();
    if cmp::max(start_a, start_b) < cmp::min(end_a, end_b) {
        intersection_time.push(cmp::max(start_a, start_b));
        intersection_time.push(cmp::min(end_a, end_b));
        Some(intersection_time)
    } else {
        None
    }
}

fn main() {
    let meeting_sec_a = vec![vec![9, 10], vec![12, 14], vec![16, 18]];
    let meeting_sec_b = vec![vec![10, 11], vec![13, 15], vec![17, 19]];

    let intersection = overlapping_meetings(meeting_sec_a, meeting_sec_b);
    println!("Overlapping meeting times: {:?}", intersection);
}
