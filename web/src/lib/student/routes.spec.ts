import { describe, expect, it } from 'vitest';
import { studentRouteMeta } from './routes';

describe('studentRouteMeta', () => {
	it('maps student pages to their sidebar section and breadcrumb title', () => {
		expect(studentRouteMeta('/dashboard')).toEqual({ active: 'dashboard', title: '工作台' });
		expect(studentRouteMeta('/dashboard/')).toEqual({ active: 'dashboard', title: '工作台' });
		expect(studentRouteMeta('/student/enroll')).toEqual({
			active: 'enroll',
			title: '选课与退课'
		});
		expect(studentRouteMeta('/student/evaluations')).toEqual({
			active: 'evaluations',
			title: '课程评价'
		});
		expect(studentRouteMeta('/student/contact')).toEqual({
			active: 'contact',
			title: '联系方式'
		});
	});

	it('falls back to the workbench section for unknown student paths', () => {
		expect(studentRouteMeta('/student/unknown')).toEqual({
			active: 'dashboard',
			title: '学生服务'
		});
	});
});
