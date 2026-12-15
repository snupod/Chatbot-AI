# ---- Build stage (context = root AI-Model) ----
FROM node:22-alpine AS build
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY . .
ARG VITE_LMS_API_URL=/api
ARG VITE_LMS_WEB_URL=https://lms.asvuro.com
ENV VITE_LMS_API_URL=$VITE_LMS_API_URL VITE_LMS_WEB_URL=$VITE_LMS_WEB_URL
RUN npm run build

# ---- Runtime: Nginx statis + proxy /api ke LMS API ----
FROM nginx:1.27-alpine
COPY --from=build /app/dist /usr/share/nginx/html
COPY nginx.conf /etc/nginx/conf.d/default.conf
EXPOSE 80
