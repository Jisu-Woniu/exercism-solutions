module BeerSong

let rec recite (startBottles: int) (takeDown: int) : string list =
    match takeDown with
    | 1 ->
        (match startBottles with
         | 0 ->
             [ "No more bottles of beer on the wall, no more bottles of beer."
               "Go to the store and buy some more, 99 bottles of beer on the wall." ]

         | 1 ->
             [ "1 bottle of beer on the wall, 1 bottle of beer."
               "Take it down and pass it around, no more bottles of beer on the wall." ]
         | 2 ->
             [ "2 bottles of beer on the wall, 2 bottles of beer."
               "Take one down and pass it around, 1 bottle of beer on the wall." ]
         | _ ->
             [ $"%d{startBottles} bottles of beer on the wall, %d{startBottles} bottles of beer."
               $"Take one down and pass it around, %d{startBottles - 1} bottles of beer on the wall." ])
    | x when x > 1 ->
        recite startBottles 1
        @ ("" :: recite (startBottles - 1) (x - 1))
    | _ -> List.empty
