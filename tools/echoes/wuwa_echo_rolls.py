from random import random as rand

def method525():
    if rand() > 2/13:
        return 7
    if rand() < 1/12:
        return 50
    if rand() < 1/11:
        return 50
    if rand() < 1/10:
        return 50
    if rand() < 1/9:
        return 50
    return 35

def method1025():
    if rand() > 2/13:
        if rand() > 2/12:
            return 14
    else:
        if rand() < 1/12:
            return 50

    if rand() < 1/11:
        return 50
    if rand() < 1/10:
        return 50
    if rand() < 1/9:
        return 50
    
    return 35

def method1525():
    if rand() > 2/13:
        if rand() > 2/12:
            if rand() > 2/11:
                return 21
        else:
            if rand() < 1/11:
                return 50
    else:
        if rand() < 1/12:
            return 50
        if rand() < 1/11:
            return 50
        
    if rand() < 1/10:
        return 50
    if rand() < 1/9:
        return 50
    
    return 35

def method2025():
    if rand() > 2/13:
        if rand() > 2/12:
            if rand() > 2/11:
                if rand() > 2/10:
                    return 28
            else:
                if rand() < 1/10:
                    return 50
        else:
            if rand() < 1/11:
                return 50
            if rand() < 1/10:
                return 50
    else:
        if rand() < 1/12:
            return 50
        if rand() < 1/11:
            return 50
        if rand() < 1/10:
            return 50
        
    if rand() < 1/9:
        return 50
    
    return 35

def methodinsta25():
    if rand() > 2/13:
        if rand() > 2/12:
            if rand() > 2/11:
                if rand() > 2/10:
                    return 35
            else:
                if rand() < 1/10:
                    return 50
        else:
            if rand() < 1/11:
                return 50
            if rand() < 1/10:
                return 50
    else:
        if rand() < 1/12:
            return 50
        if rand() < 1/11:
            return 50
        if rand() < 1/10:
            return 50
        
    if rand() < 1/9:
        return 50
    
    return 35

def test(method):
    echoes = 10000000
    results = [method() for i in range(echoes)]
    tuners = sum(results)
    sucs = results.count(50)
    print(f"{method.__name__ } avg tuners: {tuners/sucs} success rate: {sucs/echoes*100}%")

test(method525)
test(method1025)
test(method1525)
test(method2025)
test(methodinsta25)