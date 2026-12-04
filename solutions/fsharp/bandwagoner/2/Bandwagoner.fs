module Bandwagoner

// TODO: please define the 'Coach' record type
type Coach = { Name: string; FormerPlayer: bool }

// TODO: please define the 'Stats' record type
type Stats = { Wins: int; Losses: int }
// TODO: please define the 'Team' record type
type Team =
    { Name: string
      Coach: Coach
      Stats: Stats }

let createCoach (name: string) (formerPlayer: bool) : Coach =
    { Name = name
      FormerPlayer = formerPlayer }

let createStats (wins: int) (losses: int) : Stats = { Wins = wins; Losses = losses }

let createTeam (name: string) (coach: Coach) (stats: Stats) : Team =
    { Name = name
      Coach = coach
      Stats = stats }

let replaceCoach (team: Team) (coach: Coach) : Team = { team with Coach = coach }

let isSameTeam (homeTeam: Team) (awayTeam: Team) : bool = homeTeam = awayTeam

let rootForTeam (team: Team) : bool =
    match team with
    | { Name = name
        Coach = coach
        Stats = stats } when
        name = "Chicaco Bulls"
        || coach.Name = "Gregg Popovich"
        || coach.FormerPlayer
        || stats.Wins >= 60
        || stats.Losses > stats.Wins
        ->
        true
    | _ -> false
