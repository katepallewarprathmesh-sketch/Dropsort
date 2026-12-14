"""Browser smoke test for the website's silent, in-view previews.

Point DROPSORT_TEST_URL at a running site (or the component test harness).
Requires Python Playwright and a Chromium installation.
"""
import os
from playwright.sync_api import sync_playwright

url = os.environ.get('DROPSORT_TEST_URL', 'http://127.0.0.1:3007/')
chromium_path = os.environ.get('DROPSORT_CHROMIUM_PATH')
with sync_playwright() as p:
    options = {'headless': True, 'args': ['--no-sandbox', '--disable-dev-shm-usage']}
    if chromium_path:
        options['executable_path'] = chromium_path
    browser = p.chromium.launch(**options)
    page = browser.new_page(viewport={'width': 1440, 'height': 900}, reduced_motion='no-preference')
    page.goto(url, wait_until='domcontentloaded', timeout=90000)
    cards = page.locator('.video-card')
    assert cards.count() == 3
    first = cards.nth(0)
    first.scroll_into_view_if_needed()
    page.wait_for_function("!document.querySelector('video').paused", timeout=20000)
    assert first.locator('video').evaluate('(v) => v.muted && v.loop && !v.controls && v.playsInline')
    button = first.locator('.video-toggle')
    assert button.get_attribute('aria-label').startswith('Pause')
    button.click()
    assert first.locator('video').evaluate('(v) => v.paused')
    assert button.get_attribute('aria-label').startswith('Play')
    cards.last.scroll_into_view_if_needed()
    first.scroll_into_view_if_needed()
    page.wait_for_timeout(500)
    assert first.locator('video').evaluate('(v) => v.paused'), 'User pause must survive scrolling'
    button.focus()
    page.keyboard.press('Space')
    page.wait_for_function("!document.querySelector('video').paused", timeout=10000)
    cards.last.scroll_into_view_if_needed()
    page.wait_for_function("document.querySelector('video').paused", timeout=10000)
    page.close()

    reduced = browser.new_page(viewport={'width': 390, 'height': 844}, reduced_motion='reduce')
    reduced.goto(url, wait_until='domcontentloaded', timeout=90000)
    first = reduced.locator('.video-card').first
    first.scroll_into_view_if_needed()
    reduced.wait_for_timeout(1000)
    assert first.locator('video').evaluate('(v) => v.paused'), 'Reduced motion must not autoplay'
    assert reduced.evaluate('document.documentElement.scrollWidth <= innerWidth'), 'Mobile page overflows horizontally'
    button = first.locator('.video-toggle')
    rect = button.bounding_box()
    assert rect and rect['width'] >= 44 and rect['height'] >= 44
    button.click()
    reduced.wait_for_function("!document.querySelector('video').paused", timeout=10000)
    reduced.close()
    browser.close()
print('PASS: in-view muted playback, controls, user pause, keyboard, reduced motion and mobile layout')
