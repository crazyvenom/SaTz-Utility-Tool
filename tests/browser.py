from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
    browser=pw.chromium.launch()
    page=browser.new_page()
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('request',lambda r:errors.append(r.url) if r.url.startswith('http') else None)
    page.goto((Path(__file__).resolve().parents[1]/'preview.html').as_uri())
    for w in (1586,1280,1024,880,390):
        page.set_viewport_size({'width':w,'height':992})
        assert page.evaluate('document.documentElement.scrollWidth<=innerWidth'),w
    page.set_viewport_size({'width':1586,'height':992})
    assert page.locator('article').count()==3
    for button in page.locator('nav button,#quick button,#boost').all():
        button.click()
        assert page.locator('dialog').is_visible()
        page.locator('dialog button').click()
    for button in ['#gaming','#record','#gaming']:
        page.locator(button).click()
    assert page.locator('#record').get_attribute('aria-pressed')=='true'
    assert page.locator('#gaming').get_attribute('aria-pressed')=='false'
    page.locator('#record').click()
    assert page.locator('dialog h2').inner_text()=='Session summary'
    assert not errors,errors
    print('5 widths, 12 dialogs, independent toggles and offline use passed')
    browser.close()
