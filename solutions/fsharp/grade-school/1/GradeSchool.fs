module GradeSchool

type School = Map<int, string list>

let empty: School = Map([])

let add (student: string) (grade: int) (school: School) : School =
    school.Change(
        grade,
        function
        | Some (l) -> Some(List.sort (student :: l))
        | None -> Some([ student ])
    )


let roster (school: School) : string list =
    school.Values |> List.ofSeq |> List.concat

let grade (number: int) (school: School) : string list =
    if school.ContainsKey(number) then
        school[number]
    else
        []
