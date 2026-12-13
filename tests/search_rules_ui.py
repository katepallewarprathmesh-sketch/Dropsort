"""Browser regression against local shared UI + real engine; use disposable files only.
Run: python3 tests/search_rules_ui.py http://127.0.0.1:3011/
The workspace must contain Downloads/notes.txt with 'Pune studio' in its text.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright
import sys
url=sys.argv[1] if len(sys.argv)>1 else 'http://127.0.0.1:3011/'
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path='/opt/playwright/browsers/chromium-1247/chrome-linux64/chrome',args=['--no-sandbox'])
    for width in (1200,390):
        page=browser.new_page(viewport={'width':width,'height':850});page.set_default_timeout(12000)
        errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
        page.goto(url,wait_until='domcontentloaded');page.get_by_text('Rust engine ready').wait_for()
        page.get_by_role('button',name='Preview folder').click();page.get_by_text('notes.txt',exact=True).first.wait_for()
        page.get_by_role('button',name='Search',exact=True).click();page.get_by_label('What are you looking for?').fill('PUNE STUDIO');page.get_by_role('button',name='Search files').click()
        page.get_by_text('Quarterly invoice for Pune studio',exact=True).wait_for();assert page.get_by_text('Plain text, first 32 KB',exact=False).is_visible()
        assert page.get_by_role('button',name='Keyword').get_attribute('aria-pressed')=='true'
        page.get_by_role('button',name='AI similarity').click();assert page.get_by_label('Installed embedding model').is_visible();assert page.get_by_text('Quarterly invoice for Pune studio',exact=True).count()==0
        page.get_by_role('button',name='Rules',exact=True).click()
        for name,category in [('First','Documents'),('Second','Finance')]:
            page.get_by_label('Rule name').fill(name);page.get_by_label('File name contains').fill('notes');page.locator('.rules-fields select').select_option(category);page.get_by_role('button',name='Add rule').click();page.get_by_text('Rule added.',exact=False).wait_for();page.get_by_text(name,exact=True).wait_for()
        page.get_by_role('button',name='Move rule Second up').click();page.get_by_text('Rule moved.',exact=False).wait_for()
        assert page.locator('.rule-row strong').all_text_contents()==['Second','First']
        assert not page.evaluate('document.documentElement.scrollWidth > innerWidth')
        page.get_by_role('button',name='Remove rule First').click();page.get_by_role('button',name='Remove rule Second').click();page.get_by_role('button',name='Review' if width<560 else 'Review queue',exact=False).click()
        page.get_by_role('button',name='Dismiss').click();page.get_by_text('suggestions removed from review',exact=False).wait_for()
        assert not errors,errors
        print(f'PASS {width}px: local keyword search, search-mode switching, rule ordering and responsive layout')
        page.close()
    browser.close()
