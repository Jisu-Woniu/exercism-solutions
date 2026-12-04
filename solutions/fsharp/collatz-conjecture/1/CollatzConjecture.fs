module CollatzConjecture

let steps (number: int) : int option =
    if number <= 0 then
        None
    else
        let rec stepsTrail (numberInput: int, steps: int) : int =
            if numberInput = 1 then
                steps
            elif numberInput % 2 = 0 then
                stepsTrail (numberInput / 2, steps + 1)
            else
                stepsTrail (numberInput * 3 + 1, steps + 1)

        Some(stepsTrail (number, 0))
