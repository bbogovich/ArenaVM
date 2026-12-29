"""TC-1 of R-EF-009: the order of the levels is followed from exit to exit."""
import struct
import unittest

import ef_level_order as order


class LevelOrder(unittest.TestCase):
    def test_exits_are_read_from_a_maps_entities(self):
        text = b'{\n"classname" "worldspawn"\n}\n{\n"mapname" "Two"\n"classname" "target_level_change"\n}\n'
        self.assertEqual(order.exits(b"IBSP" + struct.pack("<iii", 46, 16, len(text)) + text), ["two"])

    def test_side_visits_are_left_out(self):
        levels = {"a": ["_brig", "b"], "b": ["c", "c"], "c": []}
        self.assertEqual(order.follow(levels, "a", "c", set()), ["a", "b", "c"])

    def test_it_says_where_the_order_breaks(self):
        for levels in ({"a": []}, {"a": ["b"]}, {"a": ["b", "c"], "b": [], "c": []}, {"a": ["b"], "b": ["a"]}):
            with self.assertRaises(ValueError):
                order.follow(levels, "a", "z", set())


if __name__ == "__main__":
    unittest.main()
