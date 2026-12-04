module KindergartenGarden

type Plant =
    | Radishes
    | Clover
    | Grass
    | Violets

let plants (diagram: string) (student: string) =
    let matchPlants =
        function
        | 'C' -> Clover
        | 'G' -> Grass
        | 'R' -> Radishes
        | 'V' -> Violets
        | c -> failwith $"No such plant: {c}"

    let i = (int student[0]) - (int 'A')
    let d = diagram.Split('\n')

    [ d[0][i * 2]
      d[0][i * 2 + 1]
      d[1][i * 2]
      d[1][i * 2 + 1] ]
    |> List.map matchPlants
