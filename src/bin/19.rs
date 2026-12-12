// # 19
// You are given the following information, but you may prefer to do some research for yourself.
//
// - 1 Jan 1900 was a Monday.
//
// - Thirty days has September,
//   April, June and November.
//   All the rest have thirty-one,
//   Saving February alone,
//   Which has twenty-eight, rain or shine.
//   And on leap years, twenty-nine.
//
// - A leap year occurs on any year evenly divisible by 4, but not on a century unless it is divisible by 400.
//
// How many Sundays fell on the first of the month during the twentieth century (1 Jan 1901 to 31 Dec 2000)?
//
// Answer: 171

fn is_leap(year: usize) -> bool {
    year % 400 == 0 || year % 4 == 0 && year % 100 != 0
}

fn days_in_month(month: usize, leap: bool) -> usize {
    match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn main() {
    let mut cumulative_day = 1;
    let mut sunday_first_count = 0;
    let mut weekday = 1;

    for y in 1900..2001 {
        let leap_year = is_leap(y);

        for m in 1..13 {
            if weekday == 0 {
                sunday_first_count += (y != 1900) as usize;
            }

            cumulative_day += days_in_month(m, leap_year);
            weekday = cumulative_day % 7;
        }
    }

    println!("{}", sunday_first_count); // 171
}
