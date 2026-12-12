import random

trials = 1000000

def fun(cost, pity, droprate):
    miss = 0
    drops = 0
    for i in range(trials):
        if miss == pity - 1:
            drops += 1
            miss = 0
        else:
            if random.random() < droprate:
                drops += 1
                miss = 0
            else:
                miss += 1

    result = drops / trials * 100
    print(f"{cost}-cost {pity} pity {droprate * 100}% droprate adjusted chance: {result}%")

fun(1, 8, 0.2)
fun(1, 8, 0.3)
fun(3, 4, 0.2)
fun(3, 4, 0.3)
fun(4, 2, 0.2)
fun(4, 2, 0.3)