select
    s.year
    ,sum(case when s.quarter = 'Q1' then s.revenue else 0 end) as q1_revenue
    ,sum(case when s.quarter = 'Q2' then s.revenue else 0 end) as q2_revenue
    ,sum(case when s.quarter = 'Q3' then s.revenue else 0 end) as q3_revenue
from sales s
group by
    s.year
