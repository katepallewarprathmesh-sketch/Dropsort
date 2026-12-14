"""Smoke test a running production site: navigation, new pages, and responsive layout."""
from playwright.sync_api import sync_playwright
import sys
base=(sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3011').rstrip('/')
routes=['/','/answers','/guides','/file-organizer','/sort-downloads','/rename-pdf','/organize-screenshots','/privacy','/terms']
with sync_playwright() as p:
    b=p.chromium.launch(headless=True,args=['--no-sandbox'])
    for width in [1440,390]:
        page=b.new_page(viewport={'width':width,'height':900})
        for path in routes:
            response=page.goto(base+path,wait_until='domcontentloaded',timeout=60000)
            assert response and response.status==200,(path,response.status if response else None)
            assert page.locator('h1').count()==1,path
            assert page.get_by_role('link',name='Support',exact=True).get_attribute('href').startswith('mailto:katepallewarprathmesh@gmail.com'),path
            assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'),(width,path,page.evaluate('document.documentElement.scrollWidth'))
            if path in ['/file-organizer','/sort-downloads','/rename-pdf','/organize-screenshots']:
                assert page.locator('.guide-examples article').count()==3,path
                assert page.locator('.guide-step').count()>=3,path
                assert page.locator('.guide-faq details').count()>=3,path
                first=page.locator('.guide-faq details').first
                first.locator('summary').click()
                assert first.evaluate('(node) => node.open'),path
                assert page.locator('.related-guides a').count()==3,path
        page.goto(base+'/',wait_until='domcontentloaded')
        for id in ['organizer','features','everything','pricing','faq','download']:
            assert page.locator('#'+id).count()==1,id
        assert 'no paid checkout' in page.locator('#pricing').inner_text().lower()
        assert page.locator('a[href*="checkout.dodopayments.com"]').count()==0
        page.close()
    b.close()
print('PASS: nine pages, practical guide content, support links, free-only pricing and mobile layout')
