import sys, unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'scripts'))
from train_three_class import decisions, expected

class ResearchPolicyTests(unittest.TestCase):
    def test_short_empty_and_unknown_always_abstain(self):
        self.assertEqual(decisions(['Finance','Finance','Unknown'],[1.0,1.0,1.0],['', 'x'*79, 'x'*100]),['Unknown']*3)
    def test_uncalibrated_cutoff(self):
        self.assertEqual(decisions(['Finance','Documents'],[.799,.8],['x'*80,'x'*80]),['Unknown','Documents'])
    def test_mapping_is_exact_and_defaults_unknown(self):
        self.assertEqual(expected('Invoice'),'Finance')
        self.assertEqual(expected('Birth Certificate'),'Documents')
        self.assertEqual(expected('Bill of Lading'),'Unknown')
        self.assertEqual(expected('this is not Invoice'),'Unknown')

if __name__ == '__main__':unittest.main()
