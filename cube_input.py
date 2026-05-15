import curses
import sys

colors = {
    0: "O",  # Orange
    1: "G",  # Green
    2: "R",  # Red
    3: "B",  # Blue
    4: "W",  # White
    5: "Y",  # Yellow
}
letter_to_color = {
    "o": 0,
    "g": 1,
    "r": 2,
    "b": 3,
    "w": 4,
    "y": 5,
}

state = [
    0,0,0,0,
    1,1,1,1,
    2,2,2,2,
    3,3,3,3,
    4,4,4,4,
    5,5,5,5,
]

positions = {
    # UP
    16: (2, 18),
    17: (2, 22),
    18: (3, 18),
    19: (3, 22),

    # LEFT
    12: (7, 2),
    13: (7, 6),
    14: (8, 2),
    15: (8, 6),

    # FRONT
    0: (7, 18),
    1: (7, 22),
    2: (8, 18),
    3: (8, 22),

    # RIGHT
    4: (7, 34),
    5: (7, 38),
    6: (8, 34),
    7: (8, 38),

    # BACK
    8: (7, 50),
    9: (7, 54),
    10: (8, 50),
    11: (8, 54),

    # DOWN
    20: (12, 18),
    21: (12, 22),
    22: (13, 18),
    23: (13, 22),
}

order = [
    16,17,18,19,
    12,13,14,15,
    0,1,2,3,
    4,5,6,7,
    8,9,10,11,
    20,21,22,23
]


def draw(stdscr, cursor_idx):
    stdscr.clear()

    stdscr.addstr(0, 0, "O=Orange G=Green R=Red B=Blue W=White Y=Yellow")
    stdscr.addstr(1, 0, "Arrow keys move")
    stdscr.addstr(2, 0, "Letter keys set color")
    stdscr.addstr(3, 0, "Press q to finish")

    stdscr.addstr(1, 18, "UP")
    stdscr.addstr(6, 2, "LEFT")
    stdscr.addstr(6, 18, "FRONT")
    stdscr.addstr(6, 34, "RIGHT")
    stdscr.addstr(6, 50, "BACK")
    stdscr.addstr(11, 18, "DOWN")

    current = order[cursor_idx]

    for idx, (y, x) in positions.items():
        value = colors[state[idx]]

        if idx == current:
            stdscr.addstr(y, x, f"[{value}]")
        else:
            stdscr.addstr(y, x, f" {value} ")

    stdscr.refresh()


def main(stdscr):
    curses.curs_set(0)
    stdscr.keypad(True)

    cursor_idx = 0

    while True:
        draw(stdscr, cursor_idx)

        key = stdscr.getch()

        current = order[cursor_idx]

        if key == ord("q"):
            break

        elif chr(key).lower() in letter_to_color:
            state[current] = letter_to_color[chr(key).lower()]
            cursor_idx = (cursor_idx + 1) % 24

        elif key == curses.KEY_RIGHT:
            cursor_idx = (cursor_idx + 1) % 24

        elif key == curses.KEY_LEFT:
            cursor_idx = (cursor_idx - 1) % 24

        elif key == curses.KEY_DOWN:
            cursor_idx = (cursor_idx + 2) % 24

        elif key == curses.KEY_UP:
            cursor_idx = (cursor_idx - 2) % 24


curses.wrapper(main)

sys.stdout.write(",".join(map(str, state)) + "\n")
sys.stdout.flush()