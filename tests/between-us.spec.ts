import { expect, test } from 'playwright/test';

test('daily questions rotate at midnight UTC and saved cards survive a reload', async ({ page }) => {
    await page.clock.setFixedTime(new Date('2026-12-18T23:59:59Z'));
    await page.goto('/');
    const question = page.getByRole('heading', { level: 1 });
    const today = await question.innerText();
    await page.getByRole('button', { name: 'Save question' }).click();

    await page.clock.setFixedTime(new Date('2026-12-19T00:00:00Z'));
    await page.reload();
    await expect(question).not.toHaveText(today);
    await page.getByRole('button', { name: 'Saved' }).click();
    await page.getByRole('button', { name: today, exact: true }).click();
    await expect(question).toHaveText(today);

    await page.getByRole('button', { name: 'Shuffle questions' }).click();
    await expect(question).not.toHaveText(today);
    await page.getByRole('button', { name: 'Saved' }).click();
    await page.getByRole('button', { name: 'Remove ' + today }).click();
    await expect(page.getByRole('button', { name: 'Browse questions' })).toBeVisible();
});

test('answers stay in the dialog and remain hidden until both partners are ready', async ({ page }) => {
    await page.goto('/', { waitUntil: 'networkidle' });
    const requests: string[] = [];
    page.on('request', (request) => requests.push(request.url()));
    const dialog = page.getByRole('dialog');
    const answer = page.getByRole('textbox', { name: 'Your answer' });
    const first = 'A walk by the <em>bay</em>';
    await page.getByRole('button', { name: 'Answer together' }).press('Enter');
    await dialog.getByText('Share one device').click();
    await answer.fill(first);
    await dialog.getByText('Hide my answer').click();
    await expect(dialog).not.toContainText(first);
    await dialog.getByText('I’m ready').click();
    await expect(answer).toBeEmpty();
    await expect(dialog).not.toContainText(first);
    await answer.fill('Morning coffee');
    await dialog.getByText('Reveal both').click();
    await expect(dialog).toContainText(first);
    await expect(dialog).toContainText('Morning coffee');
    await page.keyboard.press('Escape');
    await expect(page.locator('#inside')).toBeEmpty();
    expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
    expect(requests).toEqual([]);
});

test('partners can choose moods independently before the follow-up', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /Mood check-in/ }).click();
    const dialog = page.getByRole('dialog');
    await dialog.getByText('Share one device').click();
    await dialog.getByText('Happy').click();
    await expect(dialog).not.toContainText('Happy');
    await dialog.getByText('I’m ready').click();
    await dialog.getByText('Calm').click();
    await expect(dialog).toContainText('Happy');
    await expect(dialog).toContainText('Calm');
    await expect(dialog).toContainText('What would feel good?');
});

test('each five-round call game starts with a fresh match count', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /This or that/ }).click();
    const dialog = page.getByRole('dialog');
    await dialog.getByText('Play over a call').click();
    for (const matches of [3, 0, 5]) {
        for (let round = 1; round <= 5; round++) {
            await expect(dialog).toContainText(`Round ${round} of 5`);
            await dialog.getByText(round <= matches ? 'We matched' : 'Different picks').click();
            await dialog.getByText(round === 5 ? 'See results' : 'Next round').click();
        }
        await expect(dialog).toContainText(`${matches} of 5 matches`);
        await dialog.getByText('Play again').click();
    }
});

test('roulette avoids repeats and offers selectable text when clipboard access is unavailable', async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(navigator, 'clipboard', { value: undefined }));
    await page.goto('/');
    await page.getByRole('button', { name: /Date roulette/ }).click();
    const dialog = page.getByRole('dialog');
    const title = dialog.getByRole('heading');
    const first = await title.innerText();
    await dialog.getByText('Spin again').click();
    await expect(title).not.toHaveText(first);
    await dialog.getByText('Copy date idea').click();
    expect(await dialog.getByRole('textbox').inputValue()).toContain(await title.innerText());
});
