export type StudentSection = 'dashboard' | 'enroll' | 'evaluations' | 'contact';

export interface StudentRouteMeta {
	active: StudentSection;
	title: string;
}

export function studentRouteMeta(pathname: string): StudentRouteMeta {
	const path = pathname.replace(/\/+$/, '') || '/';

	if (path === '/dashboard') return { active: 'dashboard', title: '工作台' };
	if (path === '/student/enroll') return { active: 'enroll', title: '选课与退课' };
	if (path === '/student/evaluations') return { active: 'evaluations', title: '课程评价' };
	if (path === '/student/contact') return { active: 'contact', title: '联系方式' };

	return { active: 'dashboard', title: '学生服务' };
}
