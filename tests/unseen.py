"""Post-implementation evaluation only. Run like holdout.py, with an opt-in model."""
import sys
import holdout

# New wording frozen after runtime commit 7b99b44. Keep every outcome.
holdout.CASES = [
    ("能帮我点一首《雨巷》吗", "雨巷"),
    ('Put on "Silver Reef" for me.', "silver reef"),
    ("下一曲我选《雨巷》", "雨巷"),
    ("Play the song named Silver Reef", "silver reef"),
    ("《雨巷》先留到明天再听", None),
    ("I'm not asking you to play Silver Reef.", None),
    ("Which album includes Silver Reef?", None),
    ("有没有收录《雨巷》", None),
]

if __name__ == "__main__":
    sys.exit(holdout.main(*sys.argv[1:], titles=("雨巷", "Silver Reef", "Reef")))
