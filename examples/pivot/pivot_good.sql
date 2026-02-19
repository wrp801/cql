-- NOTE: if a case statement is within a function, then it should be inline
SELECT 
    s.year
    ,sum(case when s.quarter = 'Q1' then s.revenue else 0 end) as q1_revenue
    ,sum(CASE WHEN s.quarter = 'Q2' THEN s.revenue ELSE 0 END) as q2_revenue
    ,sum(case WHEN s.quarter = 'Q3' then s.revenue else 0 END) as q3_revenue 
FROM sales s 
    GROUP by s.year
