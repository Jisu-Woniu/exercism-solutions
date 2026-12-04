module OcrNumbers

let convertLine (line: string list) =
    match line with
    | [] -> None
    | head :: tail ->
        let l = head.Length

        if l % 3 = 0
           && List.forall (fun (s: string) -> s.Length = l) tail then
            line
            |> List.map (
                Seq.chunkBySize 3
                >> Seq.map System.String
                >> Seq.toList
            )
            |> List.transpose
            |> List.map (fun s ->
                match s with
                | [ " _ "; "| |"; "|_|"; "   " ] -> "0"
                | [ "   "; "  |"; "  |"; "   " ] -> "1"
                | [ " _ "; " _|"; "|_ "; "   " ] -> "2"
                | [ " _ "; " _|"; " _|"; "   " ] -> "3"
                | [ "   "; "|_|"; "  |"; "   " ] -> "4"
                | [ " _ "; "|_ "; " _|"; "   " ] -> "5"
                | [ " _ "; "|_ "; "|_|"; "   " ] -> "6"
                | [ " _ "; "  |"; "  |"; "   " ] -> "7"
                | [ " _ "; "|_|"; "|_|"; "   " ] -> "8"
                | [ " _ "; "|_|"; " _|"; "   " ] -> "9"
                | _ -> "?")
            |> String.concat ""
            |> Some
        else
            None

let convert (input: string list) =
    if input.Length % 4 <> 0 then
        None
    else
        let l =
            input
            |> List.chunkBySize 4
            |> List.map convertLine

        if (l |> List.contains None) then
            None
        else
            l |> List.choose id |> String.concat "," |> Some
