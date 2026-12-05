{{config(materialized='incremental',unique_key='id')}}

SELECT o.id,o.customer_id,o.amount
{% if var('include_status', false) %},o.status{% endif %}
FROM {{ref('orders')}} o LEFT JOIN {{ ref('customers') }} c on o.customer_id = c.id
WHERE o.amount > 0
{%- if is_incremental() %}
AND o.updated_at > (select max(updated_at) from {{this}})
{% endif %}
