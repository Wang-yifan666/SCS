import { describe, expect, it } from 'vitest';
import { toCsv } from './export';

describe('toCsv', () => {
	it('joins headers and rows with CRLF and escapes special characters', () => {
		const csv = toCsv(
			['学号', '姓名', '备注'],
			[
				['2501', '方晴', ''],
				['2502', '吴桐', '需要, "复核"']
			]
		);

		expect(csv).toBe('学号,姓名,备注\r\n2501,方晴,\r\n2502,吴桐,"需要, ""复核"""');
	});
});
