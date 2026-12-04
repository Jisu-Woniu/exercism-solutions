module Raindrops

let convert (number: int) : string =
    let p =
        (if number % 3 = 0 then "Pling" else "")
        + (if number % 5 = 0 then "Plang" else "")
        + (if number % 7 = 0 then "Plong" else "")

    if p = "" then number.ToString() else p
