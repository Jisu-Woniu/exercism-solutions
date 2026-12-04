module Clock

type Clock = { Hours: int; Minutes: int }

let create hours minutes =
    let _h =
        if minutes >= 0 then
            minutes / 60 + hours
        else
            (minutes + 1) / 60 + hours - 1

    let hours = (_h % 24 + 24) % 24
    let minutes = (minutes % 60 + 60) % 60

    { Hours = hours; Minutes = minutes }

let add minutes clock =
    create clock.Hours (clock.Minutes + minutes)

let subtract minutes clock =
    create clock.Hours (clock.Minutes - minutes)

let display (clock: Clock) : string =
    sprintf $"%02d{clock.Hours}:%02d{clock.Minutes}"
