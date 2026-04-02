pub fn is_armstrong_number(num: u32) -> bool {

   let mut input: u32 = num.clone();
   let mut digits: Vec<u32> = Vec::new();

   while input > 0 {
      digits.push(input % 10);
      input /= 10
   }

   let sum = digits.iter().fold(
      0,
      |mut acc: u32, digit: &u32| {
         acc += digit.pow(digits.len() as u32);
         acc
      },
   );

   sum == num
}
