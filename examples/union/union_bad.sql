select e.name,e.email,'employee' as type FROM employees e where e.active = 1
UNION ALL
SELECT c.name,c.email,'contractor' as type from contractors c WHERE c.active = 1
