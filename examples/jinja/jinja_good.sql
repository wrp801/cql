{{ config(materialized='incremental',unique_key='id') }}
select
    o.id
    ,o.customer_id
    ,o.amount
    {% if var('include_status', false) %}
        ,o.status
    {% endif %}
from {{ ref('orders') }} o
left join {{ ref('customers') }} c
    on o.customer_id = c.id
where
    o.amount > 0
    {%- if is_incremental() %}
        and o.updated_at > (
            select
                max(updated_at)
            from {{ this }}
        )
    {% endif %}
