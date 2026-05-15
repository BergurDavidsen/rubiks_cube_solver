import sys

colors = {
    "0": "🟧",
    "1": "🟩",
    "2": "🟥",
    "3": "🟦",
    "4": "⬜",
    "5": "🟨",
}

def face_lines(face):
    f = face
    return [
        f"{colors[f[0]]}{colors[f[1]]}",
        f"{colors[f[2]]}{colors[f[3]]}",
    ]

def render(state):
    s = [x for x in state.split(",") if x]

    faces = [s[i*4:(i+1)*4] for i in range(6)]

    def f(i):
        return face_lines(faces[i])

    up = f(4)
    left = f(3)
    front = f(0)
    right = f(1)
    back = f(2)
    down = f(5)

    print("      UP")
    print("      " + up[0])
    print("      " + up[1])
    print()

    print("LEFT FRONT RIGHT BACK")
    for i in range(2):
        print(left[i] + "   " + front[i] + "   " + right[i] + "   " + back[i])

    print()

    print("      DOWN")
    print("      " + down[0])
    print("      " + down[1])

render(sys.stdin.read().strip())