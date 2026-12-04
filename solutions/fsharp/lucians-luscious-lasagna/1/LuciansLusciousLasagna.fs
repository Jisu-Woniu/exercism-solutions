module LuciansLusciousLasagna

// TODO: define the 'expectedMinutesInOven' binding
let expectedMinutesInOven = 40

// TODO: define the 'remainingMinutesInOven' function
let remainingMinutesInOven t = expectedMinutesInOven - t

// TODO: define the 'preparationTimeInMinutes' function
let preparationTimeInMinutes m = 2 * m

// TODO: define the 'elapsedTimeInMinutes' function
let elapsedTimeInMinutes preparationTime ovenTime =
    (preparationTimeInMinutes preparationTime)
    + ovenTime
