import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from train_three_class_v3 import gratex_label
from train_three_class import decisions


class V3ResearchPolicyTests(unittest.TestCase):
    def test_insurance_scope_is_explicit_and_conservative(self):
        self.assertEqual(gratex_label('invoice'), 'Finance')
        for kind in ('first_notice_of_loss', 'photo_evidence', 'police_confirmation', 'online_form_submission', 'Invoice', ''):
            self.assertEqual(gratex_label(kind), 'Unknown')

    def test_fixed_guard_abstains_below_threshold_or_for_unknown(self):
        self.assertEqual(decisions(['Finance', 'Finance', 'Unknown'], [.81, .79, .99], ['x' * 80] * 3),
                         ['Finance', 'Unknown', 'Unknown'])


if __name__ == '__main__':
    unittest.main()
