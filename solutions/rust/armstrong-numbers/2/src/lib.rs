pub fn is_armstrong_number(num: u32) -> bool {
    if num < 10 {
        return true;
    };

    let len: u32 = if num == 0 { 1 } else { num.ilog10() + 1 };
    let mut input: u32 = num;
    let mut sum: u64 = 0;

    while input > 0 {
        let digit = (input % 10) as u64;
        sum += digit.pow(len);
        input /= 10
    }

    sum == num as u64
}
