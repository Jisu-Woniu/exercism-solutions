module InterestIsInteresting

let interestRate (balance: decimal) : single =
    if balance < 0m then 3.213f
    elif balance < 1000m then 0.5f
    elif balance < 5000m then 1.621f
    else 2.475f

let interest (balance: decimal) : decimal =
    balance * 0.01m * decimal (interestRate balance)

let annualBalanceUpdate (balance: decimal) : decimal = balance + interest balance

let amountToDonate (balance: decimal) (taxFreePercentage: float) : int =
    if balance <= 0m then
        0
    else
        int (balance * decimal taxFreePercentage * 0.02m)
