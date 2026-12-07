"""Admission and reviewer flow for a fictional library systems team."""
from collections import deque
from itertools import product

def schedule(arrivals: tuple[int, ...], duration: int, cap: int):
    """At each tick finish first, then admit; cap counts in-service work."""
    finished_at = deque()
    admitted, deferred = [], 0
    for now, count in enumerate(arrivals):
        while finished_at and finished_at[0] <= now:
            finished_at.popleft()
        for _ in range(count):
            if len(finished_at) == cap:
                deferred += 1
                continue
            done = (finished_at[-1] if finished_at else now) + duration
            finished_at.append(done)
            admitted.append((now, done))
    return admitted, deferred

def tick_oracle(arrivals: tuple[int, ...], duration: int, cap: int):
    queue, admitted, deferred = deque(), [], 0
    now, progress = 0, 0
    while now < len(arrivals) or queue:
        count = arrivals[now] if now < len(arrivals) else 0
        room = min(count, cap - len(queue))
        queue.extend([now] * room)
        deferred += count - room
        if queue:
            progress += 1
            if progress == duration:
                admitted.append((queue.popleft(), now + 1))
                progress = 0
        now += 1
    return admitted, deferred

def verify() -> None:
    checked = 0
    for trace in product(range(4), repeat=6):
        for d, c in product(range(1, 4), range(1, 5)):
            admitted, deferred = schedule(trace, d, c)
            assert (admitted, deferred) == tick_oracle(trace, d, c)
            assert len(admitted) + deferred == sum(trace)
            assert all(done >= start+d for start, done in admitted)
            checked += 1
    assert checked == 49152
    assert schedule((3, 0, 1), 2, 1) == ([(0, 2), (2, 4)], 2)
    assert schedule((3, 0, 1), 2, 3) == ([(0, 2), (0, 4), (0, 6), (2, 8)], 0)
    print(f"{checked} trace and policy checks; deferred demand remains visible")

if __name__ == "__main__":
    verify()
