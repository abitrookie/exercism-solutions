pub fn is_leap_year(year: u64) -> bool {
    let is_divisible_by4 = (year % 4) == 0;
    let is_divisible_by100 = (year % 100) == 0;
    let is_divisible_by400 = (year % 400) == 0;

    is_divisible_by4 && !is_divisible_by100 || is_divisible_by400
}
