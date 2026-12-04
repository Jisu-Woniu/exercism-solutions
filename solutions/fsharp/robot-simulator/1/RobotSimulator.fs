module RobotSimulator

type Direction =
    | North
    | East
    | South
    | West

type Position = int * int

type Robot =
    { direction: Direction
      position: Position }

let create direction position =
    { direction = direction
      position = position }

let rec move (instructions: string) (robot: Robot) =
    let moveOnce (instruction: char) (robot: Robot) =
        match instruction with
        | 'A' ->
            let x, y = robot.position

            { robot with
                position =
                    match robot.direction with
                    | North -> (x, y + 1)
                    | East -> (x + 1, y)
                    | South -> (x, y - 1)
                    | West -> (x - 1, y) }
        | 'L' ->
            { robot with
                direction =
                    match robot.direction with
                    | North -> West
                    | East -> North
                    | South -> East
                    | West -> South }
        | 'R' ->
            { robot with
                direction =
                    match robot.direction with
                    | North -> East
                    | East -> South
                    | South -> West
                    | West -> North }
        | c -> failwith $"No such instruction: {c}"

    match instructions with
    | "" -> robot
    | s when s.Length = 1 -> moveOnce s[0] robot
    | s -> moveOnce s[0] robot |> move s[1..]
