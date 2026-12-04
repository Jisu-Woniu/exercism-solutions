module GradeSchool

type School = Map<int, string list>

let empty: School = Map.empty

let add (student: string) (grade: int) (school: School) : School =
    school.Change(
        grade,
        function
        | Some (l) -> Some(List.sort (student :: l))
        | None -> Some([ student ])
    )


let roster (school: School) : string list = school.Values |> List.concat

let grade (number: int) (school: School) : string list =
    match school.TryFind number with
    | Some students -> students
    | None -> List.empty
