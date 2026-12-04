module RomanNumerals

let roman arabicNumeral =



    let thousandsPlace x =
        let hundredsPlace x thousands =
            let tensPlace x hundreds =
                let unitsPlace x tens =
                    tens
                    + match (x % 10) with
                      | 0 -> ""
                      | 4 -> "IV"
                      | 9 -> "IX"
                      | n ->
                          (if n >= 5 then "V" else "")
                          + String.init (n % 5) (fun _ -> "I")



                (match (x / 10 % 10) with
                 | 0 -> ""
                 | 4 -> "XL"
                 | 9 -> "XC"
                 | n ->
                     (if n >= 5 then "L" else "")
                     + String.init (n % 5) (fun _ -> "X"))
                |> unitsPlace x
                |> (+) hundreds


            (match (x / 100 % 10) with
             | 0 -> ""
             | 4 -> "CD"
             | 9 -> "CM"
             | n ->
                 (if n >= 5 then "D" else "")
                 + String.init (n % 5) (fun _ -> "C"))
            |> tensPlace (x % 100)
            |> (+) thousands


        (match (x / 1000 % 10) with
         | 0 -> ""
         | n -> String.init n (fun _ -> "M"))
        |> hundredsPlace (x % 1000)


    thousandsPlace arabicNumeral
