# Sorts a list of objects by different keys, then scans it.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


class Player:
    __slots__ = ("id", "team", "score")

    def __init__(self, id, team, score):
        self.id = id
        self.team = team
        self.score = score


def checksum(players):
    """A number that depends on the order of the list."""
    result = 0
    for player in players:
        result = (result * 31 + player.id) % 1_000_000_007
    return result


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 1_000_000
    random = Lcg(1)
    players = [Player(i, random.next(1000), random.next(100_000)) for i in range(n)]

    # Best score first. Players with the same score are ordered by id.
    players.sort(key=lambda player: (-player.score, player.id))
    print(f"by score: {checksum(players)}")

    # The sort is stable, so each team stays ordered by score.
    players.sort(key=lambda player: player.team)
    print(f"by team: {checksum(players)}")

    best = 0
    team = -1
    for player in players:
        if player.team != team:
            team = player.team
            best += player.score
    print(f"sum of the best scores: {best}")


if __name__ == "__main__":
    main()
