module Accumulate

let accumulate (func: 'a -> 'b) (input: 'a list) : 'b list =
    let rec accumulateTail (func: 'a -> 'b) (input: 'a list) (acc: 'b list) : 'b list =
        match input with
        | [] -> acc
        | head :: tail -> accumulateTail func tail (func head :: acc)

    accumulateTail func input [] |> List.rev

let cons h t = h :: t
